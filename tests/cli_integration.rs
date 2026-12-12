use std::fs;
use std::path::PathBuf;
use std::process::Command;

use image::{Rgb, RgbImage};

fn resma_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_resma"))
}

fn temp_dir(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("resma-test-{name}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_test_png(path: &PathBuf, w: u32, h: u32, seed: u8) {
    let mut img = RgbImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let r = ((x.wrapping_mul(3) + y + seed as u32 * 17) % 256) as u8;
            let g = ((y.wrapping_mul(5) + seed as u32 * 29) % 256) as u8;
            let b = (((x ^ y) + seed as u32 * 43) % 256) as u8;
            img.put_pixel(x, y, Rgb([r, g, b]));
        }
    }
    img.save(path).unwrap();
}

fn write_minimal_text_pdf(path: &PathBuf, text: &str) {
    let stream = format!("BT /F1 14 Tf 72 720 Td ({text}) Tj ET");
    let pdf = format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n\
         4 0 obj << /Length {} >> stream\n{}\nendstream endobj\n\
         5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         xref\n0 6\n\
         0000000000 65535 f \n\
         0000000009 00000 n \n\
         0000000058 00000 n \n\
         0000000115 00000 n \n\
         0000000241 00000 n \n\
         0000000340 00000 n \n\
         trailer << /Size 6 /Root 1 0 R >>\nstartxref\n410\n%%EOF\n",
        stream.len(),
        stream
    );
    fs::write(path, pdf.as_bytes()).unwrap();
}

#[test]
fn test_skills_list_and_get() {
    let out = Command::new(resma_bin())
        .args(["skills", "list"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["ok"], true);
    assert_eq!(val["skills"][0]["name"], "core");

    let get = Command::new(resma_bin())
        .args(["skills", "get", "core"])
        .output()
        .unwrap();
    assert!(get.status.success());
    let md = String::from_utf8_lossy(&get.stdout);
    assert!(md.contains("resma compress"));
    assert!(md.contains("resma verify"));
}

#[test]
fn test_img2pdf_inspect_compress_determinism_dedup_and_verify() {
    let dir = temp_dir("e2e");
    let img1 = dir.join("p1.png");
    let img2 = dir.join("p2.png");
    make_test_png(&img1, 900, 1200, 1);
    make_test_png(&img2, 900, 1200, 2);

    let pdf_a = dir.join("a.pdf");
    let pdf_b = dir.join("b.pdf");
    let merged = dir.join("merged.pdf");
    let comp1 = dir.join("comp1.pdf");
    let comp2 = dir.join("comp2.pdf");
    let lossless = dir.join("lossless.pdf");
    let sheet = dir.join("sheet.png");

    // 1. img2pdf (creates two PDFs sharing the same image p1.png to test cross-PDF dedup!)
    let r = Command::new(resma_bin())
        .args([
            "img2pdf",
            img1.to_str().unwrap(),
            img2.to_str().unwrap(),
            "-o",
            pdf_a.to_str().unwrap(),
            "--quality",
            "96",
        ])
        .output()
        .unwrap();
    assert!(r.status.success(), "img2pdf a failed: {}", String::from_utf8_lossy(&r.stderr));

    let r = Command::new(resma_bin())
        .args([
            "img2pdf",
            img1.to_str().unwrap(),
            "-o",
            pdf_b.to_str().unwrap(),
            "--quality",
            "96",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());

    // 2. merge
    let r = Command::new(resma_bin())
        .args([
            "merge",
            pdf_a.to_str().unwrap(),
            pdf_b.to_str().unwrap(),
            "-o",
            merged.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    let mv: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(mv["page_count"], 3);

    // 3. inspect --json
    let r = Command::new(resma_bin())
        .args(["inspect", merged.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(r.status.success());
    let iv: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(iv["page_count"], 3);
    assert_eq!(iv["encrypted"], false);

    // 4. compress --preset balanced (twice -> verify SHA-256 determinism, dedup >= 1, monotonicity!)
    for out_p in [&comp1, &comp2] {
        let r = Command::new(resma_bin())
            .args([
                "compress",
                merged.to_str().unwrap(),
                "-o",
                out_p.to_str().unwrap(),
                "--preset",
                "balanced",
            ])
            .output()
            .unwrap();
        assert!(r.status.success(), "compress failed: {}", String::from_utf8_lossy(&r.stderr));
        let cv: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
        assert_eq!(cv["ok"], true);
        assert!(cv["deduplicated_images"].as_u64().unwrap() >= 1);
        assert!(cv["output_bytes"].as_u64().unwrap() <= cv["input_bytes"].as_u64().unwrap());
    }
    assert_eq!(fs::read(&comp1).unwrap(), fs::read(&comp2).unwrap(), "compress must be byte-deterministic");

    // 5. compress --preset lossless (must preserve monotonicity and SSIM ~ 1.0)
    let r = Command::new(resma_bin())
        .args([
            "compress",
            merged.to_str().unwrap(),
            "-o",
            lossless.to_str().unwrap(),
            "--preset",
            "lossless",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    let lv: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert!(lv["worst_page_ssim"].as_f64().unwrap() >= 0.999);

    // 6. pages --select 1,-1 --rotate 90
    let pages_out = dir.join("pages.pdf");
    let r = Command::new(resma_bin())
        .args([
            "pages",
            merged.to_str().unwrap(),
            "-o",
            pages_out.to_str().unwrap(),
            "--select",
            "1,-1",
            "--rotate",
            "90",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    let pv: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(pv["page_count"], 2);

    // 7. sheet
    let r = Command::new(resma_bin())
        .args([
            "sheet",
            comp1.to_str().unwrap(),
            "-o",
            sheet.to_str().unwrap(),
            "--cols",
            "3",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    assert!(fs::metadata(&sheet).unwrap().len() > 1000);

    // 8. verify pass and verify fail (exit 1)
    let r = Command::new(resma_bin())
        .args([
            "verify",
            comp1.to_str().unwrap(),
            "--pages",
            "3",
            "--against",
            merged.to_str().unwrap(),
            "--min-ssim",
            "0.85",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());

    let r_fail = Command::new(resma_bin())
        .args(["verify", comp1.to_str().unwrap(), "--pages", "99"])
        .output()
        .unwrap();
    assert_eq!(r_fail.status.code(), Some(1));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_bad_inputs_symlink_guard_and_exit_codes() {
    let dir = temp_dir("bad-inputs");
    let empty = dir.join("empty.pdf");
    fs::write(&empty, b"").unwrap();
    let trunc = dir.join("trunc.pdf");
    fs::write(&trunc, b"%PDF-1.4\n1 0 obj << /Type /Catalog").unwrap();
    let vec_pdf = dir.join("vec.pdf");
    write_minimal_text_pdf(&vec_pdf, "Exhibit A Confidential");
    let out = dir.join("out.pdf");

    // 0-byte -> exit 2
    let r = Command::new(resma_bin())
        .args(["compress", empty.to_str().unwrap(), "-o", out.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));

    // truncated -> exit 2
    let r = Command::new(resma_bin())
        .args(["compress", trunc.to_str().unwrap(), "-o", out.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));

    // symlink aliasing input -> exit 2 and input untouched
    #[cfg(unix)]
    {
        let link = dir.join("alias.pdf");
        std::os::unix::fs::symlink(&vec_pdf, &link).unwrap();
        let orig_bytes = fs::read(&vec_pdf).unwrap();
        let r = Command::new(resma_bin())
            .args(["compress", vec_pdf.to_str().unwrap(), "-o", link.to_str().unwrap()])
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert_eq!(fs::read(&vec_pdf).unwrap(), orig_bytes);
    }

    // unreachable target on pure vector PDF -> exit 3
    let r = Command::new(resma_bin())
        .args([
            "compress",
            vec_pdf.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--target",
            "100B",
        ])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(3));

    // verify text-present and text-absent
    let r = Command::new(resma_bin())
        .args([
            "verify",
            vec_pdf.to_str().unwrap(),
            "--text-present",
            "Exhibit A",
            "--text-absent",
            "SSN-000",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());

    let _ = fs::remove_dir_all(&dir);
}
