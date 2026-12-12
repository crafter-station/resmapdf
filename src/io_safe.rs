use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{ResmaError, ResmaResult};

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub fn sha256_file(path: &Path) -> ResmaResult<String> {
    let bytes = fs::read(path)
        .map_err(|e| ResmaError::bad_input(format!("failed to read {}: {e}", path.display())))?;
    Ok(sha256_bytes(&bytes))
}

fn canonical_target(path: &Path) -> ResmaResult<PathBuf> {
    if path.exists() {
        return fs::canonicalize(path).map_err(|e| {
            ResmaError::bad_input(format!("failed to resolve path {}: {e}", path.display()))
        });
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let canon_parent = fs::canonicalize(parent).map_err(|e| {
        ResmaError::bad_input(format!(
            "output parent directory does not exist ({}): {e}",
            parent.display()
        ))
    })?;
    let name = path
        .file_name()
        .ok_or_else(|| ResmaError::bad_input(format!("invalid output path: {}", path.display())))?;
    Ok(canon_parent.join(name))
}

pub fn ensure_safe_output(inputs: &[&Path], output: &Path, in_place: bool) -> ResmaResult<()> {
    let out_canon = canonical_target(output)?;
    if !in_place {
        for input in inputs {
            let in_canon = fs::canonicalize(input).map_err(|e| {
                ResmaError::bad_input(format!("failed to resolve input {}: {e}", input.display()))
            })?;
            if in_canon == out_canon {
                return Err(ResmaError::bad_input(format!(
                    "refusing to overwrite input {} without --in-place",
                    input.display()
                )));
            }
        }
    }
    Ok(())
}

pub fn write_atomic(output: &Path, bytes: &[u8]) -> ResmaResult<()> {
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = output
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ResmaError::bad_input(format!("invalid output path: {}", output.display())))?;
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = parent.join(format!(".{file_name}.resma.{pid}.{nanos}.tmp"));

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| {
            ResmaError::bad_input(format!("cannot create temp file in {}: {e}", parent.display()))
        })?;
    if let Err(e) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(&tmp);
        return Err(ResmaError::bad_input(format!(
            "failed writing {}: {e}",
            output.display()
        )));
    }
    drop(file);

    if let Err(e) = fs::rename(&tmp, output) {
        let _ = fs::remove_file(&tmp);
        return Err(ResmaError::bad_input(format!(
            "failed moving temp file to {}: {e}",
            output.display()
        )));
    }
    Ok(())
}

pub fn parse_byte_size(spec: &str) -> ResmaResult<u64> {
    let s = spec.trim();
    if s.is_empty() {
        return Err(ResmaError::bad_input("empty byte size"));
    }
    let split = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num: f64 = s[..split]
        .parse()
        .map_err(|_| ResmaError::bad_input(format!("invalid size number: {spec}")))?;
    if !num.is_finite() || num <= 0.0 {
        return Err(ResmaError::bad_input(format!("size must be positive: {spec}")));
    }
    let unit = s[split..].trim().to_ascii_lowercase();
    let mult: f64 = match unit.as_str() {
        "" | "b" => 1.0,
        "k" | "kb" => 1_000.0,
        "kib" => 1024.0,
        "m" | "mb" => 1_000_000.0,
        "mib" => 1024.0 * 1024.0,
        "g" | "gb" => 1_000_000_000.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        _ => return Err(ResmaError::bad_input(format!("unknown size unit: {spec}"))),
    };
    Ok((num * mult).round() as u64)
}

pub fn parse_page_spec(spec: &str, total: usize) -> ResmaResult<Vec<usize>> {
    if total == 0 {
        return Err(ResmaError::bad_input("document has 0 pages"));
    }
    let resolve = |raw: &str| -> ResmaResult<usize> {
        let v: i64 = raw
            .trim()
            .parse()
            .map_err(|_| ResmaError::bad_input(format!("invalid page number: {raw}")))?;
        let idx = if v < 0 {
            total as i64 + v
        } else if v > 0 {
            v - 1
        } else {
            return Err(ResmaError::bad_input("page numbers are 1-based (0 is invalid)"));
        };
        if idx < 0 || idx >= total as i64 {
            return Err(ResmaError::bad_input(format!(
                "page {v} out of range (1..={total})"
            )));
        }
        Ok(idx as usize)
    };

    let mut out = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((a, b)) = split_range(part) {
            let start = resolve(a)?;
            let end = resolve(b)?;
            if start <= end {
                for i in start..=end {
                    out.push(i);
                }
            } else {
                for i in (end..=start).rev() {
                    out.push(i);
                }
            }
        } else {
            out.push(resolve(part)?);
        }
    }
    if out.is_empty() {
        return Err(ResmaError::bad_input("page selection resolved to 0 pages"));
    }
    Ok(out)
}

fn split_range(part: &str) -> Option<(&str, &str)> {
    let bytes = part.as_bytes();
    for i in 1..bytes.len() {
        if bytes[i] == b'-' {
            return Some((&part[..i], &part[i + 1..]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_byte_size_units() {
        assert_eq!(parse_byte_size("500B").unwrap(), 500);
        assert_eq!(parse_byte_size("2KB").unwrap(), 2_000);
        assert_eq!(parse_byte_size("2KiB").unwrap(), 2_048);
        assert_eq!(parse_byte_size("1.5MB").unwrap(), 1_500_000);
        assert_eq!(parse_byte_size("1MiB").unwrap(), 1_048_576);
        assert!(parse_byte_size("0MB").is_err());
        assert!(parse_byte_size("-5KB").is_err());
        assert!(parse_byte_size("10ZB").is_err());
    }

    #[test]
    fn test_parse_page_spec_grammar() {
        assert_eq!(parse_page_spec("1-3,7,-1", 10).unwrap(), vec![0, 1, 2, 6, 9]);
        assert_eq!(parse_page_spec("3-1", 5).unwrap(), vec![2, 1, 0]);
        assert_eq!(parse_page_spec("-2--1", 5).unwrap(), vec![3, 4]);
        assert!(parse_page_spec("0", 5).is_err());
        assert!(parse_page_spec("6", 5).is_err());
        assert!(parse_page_spec("", 5).is_err());
    }
}
