use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, Rgb, RgbImage};
use pdfium_render::prelude::*;
use qpdf::{ObjectStreamMode, QPdf, QPdfObjectLike, QPdfObjectType, QPdfScalar, StreamDataMode};
use serde::Serialize;

use crate::struct_opt::strip_doc_metadata;
use crate::error::{ResmaError, ResmaResult};
use crate::io_safe::{ensure_safe_output, parse_page_spec, sha256_bytes, write_atomic};
use crate::pdf::{
    PdfEngine, check_file_nonempty, compare_docs_ssim, extract_page_texts, open_qpdf_for_write,
};

#[derive(Debug, Serialize)]
pub struct WriteReceipt {
    pub ok: bool,
    pub op: &'static str,
    pub inputs: Vec<String>,
    pub output: String,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub output_sha256: String,
    pub page_count: usize,
}

#[derive(Debug, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub path: String,
    pub file_bytes: u64,
    pub page_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worst_page_ssim: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_ssims: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worst_page_ssimulacra2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_ssimulacra2: Option<Vec<f64>>,
    pub failures: Vec<String>,
}

pub fn run_merge(
    inputs: &[PathBuf],
    output: &Path,
    break_signatures: bool,
) -> ResmaResult<WriteReceipt> {
    if inputs.len() < 2 {
        return Err(ResmaError::bad_input("merge requires at least 2 input PDFs"));
    }
    let refs: Vec<&Path> = inputs.iter().map(|p| p.as_path()).collect();
    ensure_safe_output(&refs, output, false)?;

    let dst = QPdf::empty();
    let mut total_input_bytes = 0u64;
    let mut expected_pages = 0usize;

    for input in inputs {
        total_input_bytes += check_file_nonempty(input)?;
        let src = open_qpdf_for_write(input, break_signatures)?;
        let pages = src
            .get_pages()
            .map_err(|e| ResmaError::bad_input(format!("failed reading {}: {e}", input.display())))?;
        for page in pages {
            let copied = dst.copy_from_foreign(&page);
            dst.add_page(copied, false)
                .map_err(|e| ResmaError::bad_input(format!("failed appending page: {e}")))?;
            expected_pages += 1;
        }
    }

    let bytes = write_qpdf_deterministic(&dst)?;
    verify_reopen_pages(&bytes, expected_pages)?;
    write_atomic(output, &bytes)?;

    Ok(WriteReceipt {
        ok: true,
        op: "merge",
        inputs: inputs.iter().map(|p| p.display().to_string()).collect(),
        output: output.display().to_string(),
        input_bytes: total_input_bytes,
        output_bytes: bytes.len() as u64,
        output_sha256: sha256_bytes(&bytes),
        page_count: expected_pages,
    })
}

pub fn run_pages(
    input: &Path,
    output: &Path,
    select: Option<&str>,
    rotate: Option<i32>,
    in_place: bool,
    break_signatures: bool,
) -> ResmaResult<WriteReceipt> {
    let input_bytes = check_file_nonempty(input)?;
    ensure_safe_output(&[input], output, in_place)?;
    if let Some(r) = rotate
        && r.rem_euclid(90) != 0
    {
        return Err(ResmaError::bad_input("--rotate must be a multiple of 90"));
    }

    let src = open_qpdf_for_write(input, break_signatures)?;
    let pages = src
        .get_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed reading pages: {e}")))?;
    let total = pages.len();
    let indices = match select {
        Some(spec) => parse_page_spec(spec, total)?,
        None => (0..total).collect(),
    };

    let dst = QPdf::empty();
    for idx in &indices {
        let copied = dst.copy_from_foreign(&pages[*idx]);
        if let Some(deg) = rotate
            && copied.get_type() == QPdfObjectType::Dictionary
        {
            let d = qpdf::QPdfDictionary::from(copied.clone());
            let cur = d
                .get("/Rotate")
                .filter(|o| o.get_type() == QPdfObjectType::Integer)
                .map(|o| QPdfScalar::from(o).as_i64() as i32)
                .unwrap_or(0);
            let next = (cur + deg).rem_euclid(360);
            d.set("/Rotate", dst.new_integer(next as i64));
        }
        dst.add_page(copied, false)
            .map_err(|e| ResmaError::bad_input(format!("failed adding page: {e}")))?;
    }

    let bytes = write_qpdf_deterministic(&dst)?;
    verify_reopen_pages(&bytes, indices.len())?;
    write_atomic(output, &bytes)?;

    Ok(WriteReceipt {
        ok: true,
        op: "pages",
        inputs: vec![input.display().to_string()],
        output: output.display().to_string(),
        input_bytes,
        output_bytes: bytes.len() as u64,
        output_sha256: sha256_bytes(&bytes),
        page_count: indices.len(),
    })
}

pub fn run_strip(
    input: &Path,
    output: &Path,
    in_place: bool,
    break_signatures: bool,
) -> ResmaResult<WriteReceipt> {
    let input_bytes = check_file_nonempty(input)?;
    ensure_safe_output(&[input], output, in_place)?;
    let pdf = open_qpdf_for_write(input, break_signatures)?;
    let page_count = pdf
        .get_num_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed counting pages: {e}")))?
        as usize;
    strip_doc_metadata(&pdf);
    let bytes = write_qpdf_deterministic(&pdf)?;
    verify_reopen_pages(&bytes, page_count)?;
    write_atomic(output, &bytes)?;

    Ok(WriteReceipt {
        ok: true,
        op: "strip",
        inputs: vec![input.display().to_string()],
        output: output.display().to_string(),
        input_bytes,
        output_bytes: bytes.len() as u64,
        output_sha256: sha256_bytes(&bytes),
        page_count,
    })
}

pub fn run_img2pdf(inputs: &[PathBuf], output: &Path, quality: u8) -> ResmaResult<WriteReceipt> {
    if inputs.is_empty() {
        return Err(ResmaError::bad_input("img2pdf requires at least 1 image"));
    }
    let refs: Vec<&Path> = inputs.iter().map(|p| p.as_path()).collect();
    ensure_safe_output(&refs, output, false)?;

    let pdf = QPdf::empty();
    let mut total_input_bytes = 0u64;

    for img_path in inputs {
        let raw = std::fs::read(img_path).map_err(|e| {
            ResmaError::bad_input(format!("failed reading {}: {e}", img_path.display()))
        })?;
        total_input_bytes += raw.len() as u64;
        let decoded = image::load_from_memory(&raw).map_err(|e| {
            ResmaError::bad_input(format!("failed decoding image {}: {e}", img_path.display()))
        })?;
        let rgb = decoded.to_rgb8();
        let (w, h) = (rgb.width(), rgb.height());

        let mut jpeg_bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg_bytes, quality)
            .encode(&rgb, w, h, ColorType::Rgb8.into())
            .map_err(|e| ResmaError::bad_input(format!("jpeg encode failed: {e}")))?;

        let img_stream = pdf.new_stream(&jpeg_bytes);
        let idict = img_stream.get_dictionary();
        idict.set("/Type", pdf.new_name("/XObject"));
        idict.set("/Subtype", pdf.new_name("/Image"));
        idict.set("/Width", pdf.new_integer(w as i64));
        idict.set("/Height", pdf.new_integer(h as i64));
        idict.set("/ColorSpace", pdf.new_name("/DeviceRGB"));
        idict.set("/BitsPerComponent", pdf.new_integer(8));
        img_stream.replace_data(jpeg_bytes, pdf.new_name("/DCTDecode"), pdf.new_null());
        let img_ref = img_stream.into_indirect();

        let w_pt = (w as f64) * 72.0 / 150.0;
        let h_pt = (h as f64) * 72.0 / 150.0;
        let content_str = format!("q {w_pt:.2} 0 0 {h_pt:.2} 0 0 cm /Im0 Do Q");
        let content_stream = pdf.new_stream(content_str.as_bytes()).into_indirect();

        let xobjects = pdf.new_dictionary();
        xobjects.set("/Im0", img_ref);
        let resources = pdf.new_dictionary();
        resources.set("/XObject", xobjects);

        let mediabox = pdf.new_array();
        mediabox.push(pdf.new_integer(0));
        mediabox.push(pdf.new_integer(0));
        mediabox.push(pdf.new_real(w_pt, 2));
        mediabox.push(pdf.new_real(h_pt, 2));

        let page = pdf.new_dictionary();
        page.set("/Type", pdf.new_name("/Page"));
        page.set("/MediaBox", mediabox);
        page.set("/Resources", resources);
        page.set("/Contents", content_stream);

        pdf.add_page(page.into_indirect(), false)
            .map_err(|e| ResmaError::bad_input(format!("failed adding image page: {e}")))?;
    }

    let bytes = write_qpdf_deterministic(&pdf)?;
    verify_reopen_pages(&bytes, inputs.len())?;
    write_atomic(output, &bytes)?;

    Ok(WriteReceipt {
        ok: true,
        op: "img2pdf",
        inputs: inputs.iter().map(|p| p.display().to_string()).collect(),
        output: output.display().to_string(),
        input_bytes: total_input_bytes,
        output_bytes: bytes.len() as u64,
        output_sha256: sha256_bytes(&bytes),
        page_count: inputs.len(),
    })
}

pub fn run_sheet(
    input: &Path,
    output: &Path,
    select: Option<&str>,
    cols: usize,
    cell_width: u32,
) -> ResmaResult<WriteReceipt> {
    let input_bytes = check_file_nonempty(input)?;
    let engine = PdfEngine::load()?;
    let doc = engine.open_file(input)?;
    let total = doc.pages().len() as usize;
    let indices = match select {
        Some(spec) => parse_page_spec(spec, total)?,
        None => (0..total.min(16)).collect(),
    };

    let cols = cols.max(1).min(indices.len().max(1));
    let rows = indices.len().div_ceil(cols);
    let mut rendered: Vec<RgbImage> = Vec::with_capacity(indices.len());
    let mut max_h = 1u32;

    for idx in &indices {
        let page = doc
            .pages()
            .get(*idx as i32)
            .map_err(|e| ResmaError::bad_input(format!("page {} error: {e}", idx + 1)))?;
        let bmp = page
            .render_with_config(&PdfRenderConfig::new().set_target_width(cell_width as i32))
            .map_err(|e| ResmaError::bad_input(format!("render failed: {e}")))?;
        let rgb = bmp
            .as_image()
            .map_err(|e| ResmaError::bad_input(format!("bitmap convert failed: {e}")))?
            .into_rgb8();
        max_h = max_h.max(rgb.height());
        rendered.push(rgb);
    }

    let pad = 16u32;
    let canvas_w = (cols as u32) * (cell_width + pad) + pad;
    let canvas_h = (rows as u32) * (max_h + pad) + pad;
    let mut canvas = RgbImage::from_pixel(canvas_w, canvas_h, Rgb([236, 236, 240]));

    for (i, thumb) in rendered.iter().enumerate() {
        let r = (i / cols) as u32;
        let c = (i % cols) as u32;
        let x0 = pad + c * (cell_width + pad);
        let y0 = pad + r * (max_h + pad);
        for y in 0..thumb.height() {
            for x in 0..thumb.width() {
                if x0 + x < canvas_w && y0 + y < canvas_h {
                    canvas.put_pixel(x0 + x, y0 + y, *thumb.get_pixel(x, y));
                }
            }
        }
    }

    let mut png_bytes = Vec::new();
    image::DynamicImage::ImageRgb8(canvas)
        .write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)
        .map_err(|e| ResmaError::bad_input(format!("png encode failed: {e}")))?;
    write_atomic(output, &png_bytes)?;

    Ok(WriteReceipt {
        ok: true,
        op: "sheet",
        inputs: vec![input.display().to_string()],
        output: output.display().to_string(),
        input_bytes,
        output_bytes: png_bytes.len() as u64,
        output_sha256: sha256_bytes(&png_bytes),
        page_count: indices.len(),
    })
}

pub struct VerifyOptions<'a> {
    pub path: &'a Path,
    pub max_size: Option<u64>,
    pub expected_pages: Option<usize>,
    pub against: Option<&'a Path>,
    pub min_ssim: f64,
    pub text_present: &'a [String],
    pub text_absent: &'a [String],
}

pub fn run_verify(opts: VerifyOptions<'_>) -> ResmaResult<VerifyReport> {
    let file_bytes = check_file_nonempty(opts.path)?;
    let engine = PdfEngine::load()?;
    let doc = engine.open_file(opts.path)?;
    let page_count = doc.pages().len() as usize;
    let mut failures = Vec::new();

    if let Some(max) = opts.max_size
        && file_bytes > max
    {
        failures.push(format!("file_bytes {file_bytes} exceeds max_size {max}"));
    }
    if let Some(exp) = opts.expected_pages
        && page_count != exp
    {
        failures.push(format!("page_count {page_count} != expected {exp}"));
    }

    if !opts.text_present.is_empty() || !opts.text_absent.is_empty() {
        let joined = extract_page_texts(&doc).join("\n");
        for needle in opts.text_present {
            if !joined.contains(needle) {
                failures.push(format!("required text not found: {needle:?}"));
            }
        }
        for forbidden in opts.text_absent {
            if joined.contains(forbidden) {
                failures.push(format!("forbidden text still present: {forbidden:?}"));
            }
        }
    }

    let mut worst_page_ssim = None;
    let mut page_ssims = None;
    let mut worst_page_ssimulacra2 = None;
    let mut page_ssimulacra2 = None;
    if let Some(against_path) = opts.against {
        let orig = engine.open_file(against_path)?;
        match compare_docs_ssim(&orig, &doc, 640) {
            Ok((worst, scores)) => {
                worst_page_ssim = Some(worst);
                page_ssims = Some(scores);
                if worst < opts.min_ssim {
                    failures.push(format!(
                        "worst_page_ssim {worst:.4} < min_ssim {:.4}",
                        opts.min_ssim
                    ));
                }
            }
            Err(e) => failures.push(e.message),
        }
        if let Ok((w2, s2)) = crate::pdf::compare_docs_ssimulacra2(&orig, &doc, 768) {
            worst_page_ssimulacra2 = Some(w2);
            page_ssimulacra2 = Some(s2);
        }
    }

    let report = VerifyReport {
        ok: failures.is_empty(),
        path: opts.path.display().to_string(),
        file_bytes,
        page_count,
        worst_page_ssim,
        page_ssims,
        worst_page_ssimulacra2,
        page_ssimulacra2,
        failures,
    };

    if report.ok {
        Ok(report)
    } else {
        Err(ResmaError::verify_failed(
            "verification failed",
            serde_json::to_value(&report).unwrap_or_default(),
        ))
    }
}

fn write_qpdf_deterministic(pdf: &QPdf) -> ResmaResult<Vec<u8>> {
    let mut writer = pdf.writer();
    writer
        .object_stream_mode(ObjectStreamMode::Generate)
        .stream_data_mode(StreamDataMode::Compress)
        .compress_streams(true)
        .preserve_unreferenced_objects(false)
        .deterministic_id(true);
    writer
        .write_to_memory()
        .map_err(|e| ResmaError::bad_input(format!("qpdf write failed: {e}")))
}

fn verify_reopen_pages(bytes: &[u8], expected_pages: usize) -> ResmaResult<()> {
    let engine = PdfEngine::load()?;
    let doc = engine.open_bytes(bytes)?;
    let actual = doc.pages().len() as usize;
    if actual != expected_pages {
        return Err(ResmaError::verify_failed(
            format!("fail-closed reopen check failed: expected {expected_pages} pages, got {actual}"),
            serde_json::json!({ "expected_pages": expected_pages, "actual_pages": actual }),
        ));
    }
    Ok(())
}
