use std::collections::HashSet;
use std::fs;
use std::path::Path;

use pdfium_render::prelude::*;
use qpdf::{QPdf, QPdfArray, QPdfDictionary, QPdfObjectLike, QPdfObjectType, QPdfScalar, QPdfStream};

use crate::error::{ResmaError, ResmaResult};
use crate::setup::find_pdfium_lib;

pub struct PdfEngine {
    pub pdfium: Pdfium,
}

impl PdfEngine {
    pub fn load() -> ResmaResult<Self> {
        let lib_path = find_pdfium_lib().ok_or_else(|| {
            ResmaError::bad_input(
                "libpdfium not found. Run `resma setup` to install the pinned pdfium library.",
            )
        })?;
        let bindings = Pdfium::bind_to_library(&lib_path).map_err(|e| {
            ResmaError::bad_input(format!(
                "failed to load libpdfium from {}: {e}",
                lib_path.display()
            ))
        })?;
        Ok(Self {
            pdfium: Pdfium::new(bindings),
        })
    }

    pub fn open_file<'a>(&'a self, path: &Path) -> ResmaResult<PdfDocument<'a>> {
        self.pdfium
            .load_pdf_from_file(path, None)
            .map_err(|e| map_pdfium_error(e, path))
    }

    pub fn open_bytes<'a>(&'a self, bytes: &'a [u8]) -> ResmaResult<PdfDocument<'a>> {
        self.pdfium
            .load_pdf_from_byte_slice(bytes, None)
            .map_err(|e| {
                if matches!(
                    e,
                    PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError)
                ) {
                    ResmaError::encrypted_or_signed("encrypted", "PDF is password-protected")
                } else {
                    ResmaError::bad_input(format!("failed to parse PDF in pdfium: {e}"))
                }
            })
    }
}

fn map_pdfium_error(e: PdfiumError, path: &Path) -> ResmaError {
    if matches!(
        e,
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError)
    ) {
        ResmaError::encrypted_or_signed(
            "encrypted",
            format!("{} is encrypted / password-protected", path.display()),
        )
    } else {
        ResmaError::bad_input(format!("failed to open {}: {e}", path.display()))
    }
}

pub fn check_file_nonempty(path: &Path) -> ResmaResult<u64> {
    let meta = fs::metadata(path)
        .map_err(|e| ResmaError::bad_input(format!("cannot read {}: {e}", path.display())))?;
    if !meta.is_file() {
        return Err(ResmaError::bad_input(format!(
            "{} is not a regular file",
            path.display()
        )));
    }
    if meta.len() == 0 {
        return Err(ResmaError::bad_input(format!(
            "{} is empty (0 bytes)",
            path.display()
        )));
    }
    Ok(meta.len())
}

pub fn open_qpdf_for_write(path: &Path, break_signatures: bool) -> ResmaResult<QPdf> {
    check_file_nonempty(path)?;
    let pdf = QPdf::read(path).map_err(|e| {
        let msg = e.to_string();
        if msg.to_ascii_lowercase().contains("password") {
            ResmaError::encrypted_or_signed(
                "encrypted",
                format!("{} is password-protected", path.display()),
            )
        } else {
            ResmaError::bad_input(format!("failed to parse {}: {msg}", path.display()))
        }
    })?;
    if pdf.is_encrypted() {
        return Err(ResmaError::encrypted_or_signed(
            "encrypted",
            format!("{} is encrypted; refused in v0.1", path.display()),
        ));
    }
    if !break_signatures && has_digital_signature(&pdf) {
        return Err(ResmaError::encrypted_or_signed(
            "signed",
            format!(
                "{} contains a digital signature; re-run with --break-signatures to modify",
                path.display()
            ),
        ));
    }
    Ok(pdf)
}

pub fn has_digital_signature(pdf: &QPdf) -> bool {
    let Some(root) = pdf.get_root() else {
        return false;
    };
    if let Some(perms) = root.get("/Perms")
        && perms.get_type() == QPdfObjectType::Dictionary
    {
        let perms_dict = QPdfDictionary::from(perms);
        if perms_dict.has("/DocMDP") || perms_dict.has("/UR3") {
            return true;
        }
    }
    if let Some(acro) = root.get("/AcroForm")
        && acro.get_type() == QPdfObjectType::Dictionary
    {
        let acro_dict = QPdfDictionary::from(acro);
        if let Some(sig_flags) = acro_dict.get("/SigFlags")
            && sig_flags.get_type() == QPdfObjectType::Integer
            && QPdfScalar::from(sig_flags).as_i64() > 0
        {
            return true;
        }
        if let Some(fields) = acro_dict.get("/Fields")
            && fields.get_type() == QPdfObjectType::Array
        {
            let arr = QPdfArray::from(fields);
            for item in arr.iter() {
                if item.get_type() == QPdfObjectType::Dictionary {
                    let fd = QPdfDictionary::from(item);
                    if let Some(ft) = fd.get("/FT")
                        && ft.get_type() == QPdfObjectType::Name
                        && ft.as_name() == "/Sig"
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn collect_page_image_streams(pdf: &QPdf) -> ResmaResult<Vec<(usize, QPdfStream)>> {
    let pages = pdf
        .get_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed listing pages: {e}")))?;
    let mut visited_forms = HashSet::new();
    let mut out = Vec::new();
    for (page_idx, page_dict) in pages.into_iter().enumerate() {
        if let Some(res) = page_dict.get("/Resources")
            && res.get_type() == QPdfObjectType::Dictionary
        {
            walk_resources(
                page_idx,
                &QPdfDictionary::from(res),
                &mut visited_forms,
                &mut out,
            );
        }
    }
    Ok(out)
}

fn walk_resources(
    page_idx: usize,
    resources: &QPdfDictionary,
    visited_forms: &mut HashSet<u32>,
    out: &mut Vec<(usize, QPdfStream)>,
) {
    let Some(xobjs) = resources.get("/XObject") else {
        return;
    };
    if xobjs.get_type() != QPdfObjectType::Dictionary {
        return;
    }
    let xdict = QPdfDictionary::from(xobjs);
    for key in xdict.keys() {
        let Some(val) = xdict.get(&key) else {
            continue;
        };
        if val.get_type() != QPdfObjectType::Stream {
            continue;
        }
        let stream = QPdfStream::from(val);
        let dict = stream.get_dictionary();
        let subtype = dict
            .get("/Subtype")
            .filter(|o| o.get_type() == QPdfObjectType::Name)
            .map(|o| o.as_name());
        match subtype.as_deref() {
            Some("/Image") => out.push((page_idx, stream)),
            Some("/Form") => {
                let id = stream.get_id();
                if id != 0 && !visited_forms.insert(id) {
                    continue;
                }
                if let Some(sub_res) = dict.get("/Resources")
                    && sub_res.get_type() == QPdfObjectType::Dictionary
                {
                    walk_resources(
                        page_idx,
                        &QPdfDictionary::from(sub_res),
                        visited_forms,
                        out,
                    );
                }
            }
            _ => {}
        }
    }
}

pub fn render_page_luma(doc: &PdfDocument<'_>, page_idx: usize, max_dim: u16) -> ResmaResult<(Vec<f64>, usize, usize)> {
    let page = doc
        .pages()
        .get(page_idx as i32)
        .map_err(|e| ResmaError::bad_input(format!("cannot get page {}: {e}", page_idx + 1)))?;
    let w_pt = page.width().value.max(1.0);
    let h_pt = page.height().value.max(1.0);
    let scale = (max_dim as f32) / w_pt.max(h_pt);
    let target_w = (w_pt * scale).round().clamp(16.0, max_dim as f32) as i32;
    let target_h = (h_pt * scale).round().clamp(16.0, max_dim as f32) as i32;

    let bitmap = page
        .render_with_config(
            &PdfRenderConfig::new()
                .set_target_width(target_w)
                .set_maximum_height(target_h),
        )
        .map_err(|e| ResmaError::bad_input(format!("failed to render page {}: {e}", page_idx + 1)))?;
    let img = bitmap
        .as_image()
        .map_err(|e| ResmaError::bad_input(format!("bitmap convert failed: {e}")))?
        .into_rgb8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut luma = Vec::with_capacity(w * h);
    for px in img.pixels() {
        let y = 0.299 * (px[0] as f64) + 0.587 * (px[1] as f64) + 0.114 * (px[2] as f64);
        luma.push(y);
    }
    Ok((luma, w, h))
}

pub fn compute_ssim(a: &[f64], b: &[f64], w: usize, h: usize) -> f64 {
    if a.len() != b.len() || w == 0 || h == 0 {
        return 0.0;
    }
    const C1: f64 = 6.5025;
    const C2: f64 = 58.5225;
    const BLOCK: usize = 8;

    let bx_count = (w / BLOCK).max(1);
    let by_count = (h / BLOCK).max(1);
    let mut sum = 0.0;
    let mut count = 0usize;

    for by in 0..by_count {
        let y0 = by * BLOCK;
        let y1 = (y0 + BLOCK).min(h);
        for bx in 0..bx_count {
            let x0 = bx * BLOCK;
            let x1 = (x0 + BLOCK).min(w);
            let n = ((x1 - x0) * (y1 - y0)) as f64;
            let mut mean_a = 0.0;
            let mut mean_b = 0.0;
            for y in y0..y1 {
                let row = y * w;
                for x in x0..x1 {
                    mean_a += a[row + x];
                    mean_b += b[row + x];
                }
            }
            mean_a /= n;
            mean_b /= n;
            let mut var_a = 0.0;
            let mut var_b = 0.0;
            let mut cov = 0.0;
            for y in y0..y1 {
                let row = y * w;
                for x in x0..x1 {
                    let da = a[row + x] - mean_a;
                    let db = b[row + x] - mean_b;
                    var_a += da * da;
                    var_b += db * db;
                    cov += da * db;
                }
            }
            var_a /= n;
            var_b /= n;
            cov /= n;
            let num = (2.0 * mean_a * mean_b + C1) * (2.0 * cov + C2);
            let den = (mean_a * mean_a + mean_b * mean_b + C1) * (var_a + var_b + C2);
            sum += (num / den).clamp(-1.0, 1.0);
            count += 1;
        }
    }
    if count == 0 { 1.0 } else { sum / (count as f64) }
}

pub fn extract_page_texts(doc: &PdfDocument<'_>) -> Vec<String> {
    doc.pages()
        .iter()
        .map(|p| {
            p.text()
                .map(|t| normalize_ws(&t.all()))
                .unwrap_or_default()
        })
        .collect()
}

pub fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn compare_docs_ssim(
    orig: &PdfDocument<'_>,
    cand: &PdfDocument<'_>,
    render_dim: u16,
) -> ResmaResult<(f64, Vec<f64>)> {
    let orig_n = orig.pages().len() as usize;
    let cand_n = cand.pages().len() as usize;
    if orig_n != cand_n {
        return Err(ResmaError::verify_failed(
            format!("page count mismatch: expected {orig_n}, got {cand_n}"),
            serde_json::json!({ "expected_pages": orig_n, "actual_pages": cand_n }),
        ));
    }
    let mut scores = Vec::with_capacity(orig_n);
    let mut worst = 1.0f64;
    for i in 0..orig_n {
        let (la, wa, ha) = render_page_luma(orig, i, render_dim)?;
        let (lb, wb, hb) = render_page_luma(cand, i, render_dim)?;
        let ssim = if wa == wb && ha == hb {
            compute_ssim(&la, &lb, wa, ha)
        } else {
            0.0
        };
        worst = worst.min(ssim);
        scores.push((ssim * 10_000.0).round() / 10_000.0);
    }
    Ok(((worst * 10_000.0).round() / 10_000.0, scores))
}

pub fn render_page_rgb(
    doc: &PdfDocument<'_>,
    page_idx: usize,
    max_dim: u16,
) -> ResmaResult<image::RgbImage> {
    let page = doc
        .pages()
        .get(page_idx as i32)
        .map_err(|e| ResmaError::bad_input(format!("cannot get page {}: {e}", page_idx + 1)))?;
    let w_pt = page.width().value.max(1.0);
    let h_pt = page.height().value.max(1.0);
    let scale = (max_dim as f32) / w_pt.max(h_pt);
    let target_w = (w_pt * scale).round().clamp(16.0, max_dim as f32) as i32;
    let target_h = (h_pt * scale).round().clamp(16.0, max_dim as f32) as i32;

    let bitmap = page
        .render_with_config(
            &PdfRenderConfig::new()
                .set_target_width(target_w)
                .set_maximum_height(target_h),
        )
        .map_err(|e| ResmaError::bad_input(format!("failed to render page {}: {e}", page_idx + 1)))?;
    Ok(bitmap
        .as_image()
        .map_err(|e| ResmaError::bad_input(format!("bitmap convert failed: {e}")))?
        .into_rgb8())
}

pub fn compare_docs_ssimulacra2(
    orig: &PdfDocument<'_>,
    cand: &PdfDocument<'_>,
    render_dim: u16,
) -> ResmaResult<(f64, Vec<f64>)> {
    let orig_n = orig.pages().len() as usize;
    let cand_n = cand.pages().len() as usize;
    if orig_n != cand_n {
        return Err(ResmaError::verify_failed(
            format!("page count mismatch: expected {orig_n}, got {cand_n}"),
            serde_json::json!({ "expected_pages": orig_n, "actual_pages": cand_n }),
        ));
    }
    let mut scores = Vec::with_capacity(orig_n);
    let mut worst = 100.0f64;
    for i in 0..orig_n {
        let a = render_page_rgb(orig, i, render_dim)?;
        let b = render_page_rgb(cand, i, render_dim)?;
        let s = crate::img_decode::ssimulacra2_rgb(&a, &b).unwrap_or(-100.0);
        worst = worst.min(s);
        scores.push((s * 100.0).round() / 100.0);
    }
    Ok(((worst * 100.0).round() / 100.0, scores))
}

pub fn compare_docs_fused(
    orig: &PdfDocument<'_>,
    cand: &PdfDocument<'_>,
    render_dim: u16,
    max_pages: usize,
) -> ResmaResult<(f64, Vec<f64>, f64, Vec<f64>)> {
    let orig_n = orig.pages().len() as usize;
    let cand_n = cand.pages().len() as usize;
    if orig_n != cand_n {
        return Err(ResmaError::verify_failed(
            format!("page count mismatch: expected {orig_n}, got {cand_n}"),
            serde_json::json!({ "expected_pages": orig_n, "actual_pages": cand_n }),
        ));
    }
    let indices: Vec<usize> = if max_pages == 0 || orig_n <= max_pages {
        (0..orig_n).collect()
    } else {
        (0..max_pages)
            .map(|k| (k * (orig_n - 1)) / (max_pages - 1))
            .collect()
    };
    let mut ssims = Vec::with_capacity(indices.len());
    let mut s2s = Vec::with_capacity(indices.len());
    let mut worst_ssim = 1.0f64;
    let mut worst_s2 = 100.0f64;
    for i in indices {
        let a = render_page_rgb(orig, i, render_dim)?;
        let b = render_page_rgb(cand, i, render_dim)?;
        let s2 = crate::img_decode::ssimulacra2_rgb(&a, &b).unwrap_or(-100.0);
        let (w, h) = (a.width() as usize, a.height() as usize);
        let to_luma = |img: &image::RgbImage| -> Vec<f64> {
            img.pixels()
                .map(|px| 0.299 * px[0] as f64 + 0.587 * px[1] as f64 + 0.114 * px[2] as f64)
                .collect()
        };
        let ssim = if w == b.width() as usize && h == b.height() as usize {
            compute_ssim(&to_luma(&a), &to_luma(&b), w, h)
        } else {
            0.0
        };
        worst_ssim = worst_ssim.min(ssim);
        worst_s2 = worst_s2.min(s2);
        ssims.push((ssim * 10_000.0).round() / 10_000.0);
        s2s.push((s2 * 100.0).round() / 100.0);
    }
    Ok((
        (worst_ssim * 10_000.0).round() / 10_000.0,
        ssims,
        (worst_s2 * 100.0).round() / 100.0,
        s2s,
    ))
}
