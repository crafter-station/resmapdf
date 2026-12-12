use std::path::Path;

use rayon::prelude::*;
use serde::Serialize;

use crate::error::{ResmaError, ResmaResult};
use crate::img_decode::extract_all_image_jobs;
use crate::io_safe::{ensure_safe_output, sha256_bytes, sha256_file, write_atomic};
use crate::pdf::{
    PdfEngine, check_file_nonempty, compare_docs_fused, extract_page_texts, open_qpdf_for_write,
};
use crate::pdf_apply::{apply_payload_to_pdf, write_qpdf_opt};
use crate::rdo::{
    ImageClass, ImageProblem, solve_global_rdo, solve_image_candidates, step_down_best_marginal,
};
use crate::struct_opt::{
    deduplicate_all_images_and_smasks, recompress_all_non_image_flate_streams,
    resolve_image_rendered_inches, strip_doc_metadata, strip_nested_bloat,
};

#[derive(Debug, Serialize)]
pub struct OptImageReport {
    pub obj_id: u32,
    pub class: ImageClass,
    pub orig_dims: [u32; 2],
    pub orig_bytes: usize,
    pub effective_dpi: f64,
    pub chosen_codec: String,
    pub new_bytes: usize,
    pub local_ssimulacra2: f64,
}

#[derive(Debug, Serialize)]
pub struct OptReceipt {
    pub ok: bool,
    pub op: &'static str,
    pub input: String,
    pub output: Option<String>,
    pub dry_run: bool,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub savings_pct: f64,
    pub input_sha256: String,
    pub output_sha256: String,
    pub target_bytes: Option<u64>,
    pub min_ssimulacra2_floor: f64,
    pub worst_page_ssimulacra2: f64,
    pub page_ssimulacra2: Vec<f64>,
    pub worst_page_ssim: f64,
    pub page_ssims: Vec<f64>,
    pub deduplicated_images: usize,
    pub mrc_pages: usize,
    pub flate_recompressed_streams: usize,
    pub text_preserved: bool,
    pub images: Vec<OptImageReport>,
    pub warnings: Vec<String>,
}

pub struct OptOptions<'a> {
    pub input: &'a Path,
    pub output: Option<&'a Path>,
    pub target_bytes: Option<u64>,
    pub min_ssimulacra2: f64,
    pub lossless_only: bool,
    pub allow_mrc: bool,
    pub allow_fonts: bool,
    pub strip_metadata: bool,
    pub in_place: bool,
    pub dry_run: bool,
    pub break_signatures: bool,
    pub verify_all: bool,
}

pub fn run_opt(opts: OptOptions<'_>) -> ResmaResult<OptReceipt> {
    let input_bytes = check_file_nonempty(opts.input)?;
    let input_sha256 = sha256_file(opts.input)?;

    if !opts.dry_run {
        let out_path = opts
            .output
            .ok_or_else(|| ResmaError::bad_input("missing -o/--output path (or pass --dry-run)"))?;
        ensure_safe_output(&[opts.input], out_path, opts.in_place)?;
    }

    let pdf = open_qpdf_for_write(opts.input, opts.break_signatures)?;
    if opts.strip_metadata || opts.target_bytes.is_some() {
        strip_doc_metadata(&pdf);
    }
    strip_nested_bloat(&pdf);

    let engine = PdfEngine::load()?;
    let orig_doc = engine.open_file(opts.input)?;
    let orig_pages = orig_doc.pages().len() as usize;
    let orig_texts = extract_page_texts(&orig_doc);

    let deduplicated_images = deduplicate_all_images_and_smasks(&pdf)?;
    let ctm_sizes = resolve_image_rendered_inches(&pdf);
    let jobs = extract_all_image_jobs(&pdf, &ctm_sizes)?;

    let allow_mrc = opts.allow_mrc && !opts.lossless_only;
    let min_floor = opts.min_ssimulacra2;
    let target_mode = opts.target_bytes.is_some();
    let lossless_only = opts.lossless_only;

    let mut problems: Vec<ImageProblem> = jobs
        .into_par_iter()
        .filter_map(|job| solve_image_candidates(job, allow_mrc, min_floor, target_mode, lossless_only))
        .collect();
    problems.sort_by_key(|p| p.obj_id);

    let orig_image_sum: usize = problems.iter().map(|p| p.orig_bytes).sum();
    let structural_overhead = (input_bytes as usize).saturating_sub(orig_image_sum);
    solve_global_rdo(
        &mut problems,
        structural_overhead,
        if lossless_only {
            None
        } else {
            opts.target_bytes.map(|t| t as usize)
        },
        opts.min_ssimulacra2,
    );

    let mut mrc_pages = 0usize;
    let mut warnings = Vec::new();
    for p in &problems {
        let chosen = &p.candidates[p.chosen_idx];
        apply_payload_to_pdf(&pdf, p.obj_id, p.obj_gen, &chosen.payload, &mut mrc_pages)?;
    }
    let flate_recompressed_streams = recompress_all_non_image_flate_streams(&pdf);
    let pre_font_bytes = write_qpdf_opt(&pdf)?;

    // Fail-closed font subsetting & dedup: only keep if pdfium confirms identical text AND no visual regression!
    let font_stats = if opts.allow_fonts {
        crate::font_opt::optimize_fonts(&pdf)
    } else {
        crate::font_opt::FontOptStats::default()
    };
    let mut final_bytes = if font_stats.bytes_saved > 0 || font_stats.deduplicated_fonts > 0 {
        let post_font_bytes = write_qpdf_opt(&pdf)?;
        if post_font_bytes.len() < pre_font_bytes.len() {
            let ok_font = match (engine.open_bytes(&pre_font_bytes), engine.open_bytes(&post_font_bytes)) {
                (Ok(d_pre), Ok(d_post)) => {
                    d_post.pages().len() as usize == orig_pages
                        && extract_page_texts(&d_post) == orig_texts
                        && compare_docs_fused(&d_pre, &d_post, 480, 6)
                            .map(|(w, _, _, _)| w >= 0.992)
                            .unwrap_or(false)
                }
                _ => false,
            };
            if ok_font {
                post_font_bytes
            } else {
                warnings.push("rolled back font subsetting after fail-closed visual/text check".to_string());
                pre_font_bytes
            }
        } else {
            pre_font_bytes
        }
    } else {
        pre_font_bytes
    };

    if let Some(target) = opts.target_bytes {
        let mut iter = 0usize;
        while (final_bytes.len() as u64) > target && iter < 6 {
            iter += 1;
            if !step_down_best_marginal(&mut problems, opts.min_ssimulacra2) {
                break;
            }
            let fresh = open_qpdf_for_write(opts.input, opts.break_signatures)?;
            if opts.strip_metadata || opts.target_bytes.is_some() {
                strip_doc_metadata(&fresh);
            }
            strip_nested_bloat(&fresh);
            let _ = deduplicate_all_images_and_smasks(&fresh);
            mrc_pages = 0;
            for p in &problems {
                apply_payload_to_pdf(
                    &fresh,
                    p.obj_id,
                    p.obj_gen,
                    &p.candidates[p.chosen_idx].payload,
                    &mut mrc_pages,
                )?;
            }
            let _ = recompress_all_non_image_flate_streams(&fresh);
            final_bytes = write_qpdf_opt(&fresh)?;
        }
    }

    if opts.target_bytes.is_none() && (final_bytes.len() as u64) >= input_bytes {
        final_bytes = std::fs::read(opts.input)
            .map_err(|e| ResmaError::bad_input(format!("failed reading input: {e}")))?;
        warnings.push("kept original bytes to guarantee monotonicity".to_string());
    }

    let cand_doc = engine.open_bytes(&final_bytes)?;
    if cand_doc.pages().len() as usize != orig_pages {
        return Err(ResmaError::verify_failed(
            "opt output altered page count",
            serde_json::json!({ "expected": orig_pages, "actual": cand_doc.pages().len() }),
        ));
    }
    if extract_page_texts(&cand_doc) != orig_texts {
        return Err(ResmaError::verify_failed(
            "opt output altered extracted text",
            serde_json::json!({ "text_preserved": false }),
        ));
    }

    let verify_sample = if opts.verify_all { 0 } else { 6 };
    let (worst_ssim, page_ssims, worst_ssim2, page_ssim2) =
        compare_docs_fused(&orig_doc, &cand_doc, 600, verify_sample)?;
    drop(cand_doc);

    if let Some(target) = opts.target_bytes
        && (final_bytes.len() as u64) > target
    {
        return Err(ResmaError::target_unreachable(
            format!(
                "target {} bytes unreachable above SSIMULACRA2 {:.1}; minimum achieved is {} bytes (SSIMULACRA2 {:.2}, SSIM {:.4})",
                target,
                opts.min_ssimulacra2,
                final_bytes.len(),
                worst_ssim2,
                worst_ssim
            ),
            serde_json::json!({
                "input_bytes": input_bytes,
                "target_bytes": target,
                "min_achievable_bytes": final_bytes.len(),
                "worst_page_ssimulacra2": worst_ssim2,
                "worst_page_ssim": worst_ssim,
            }),
        ));
    }

    let image_reports = problems
        .iter()
        .map(|p| {
            let c = &p.candidates[p.chosen_idx];
            OptImageReport {
                obj_id: p.obj_id,
                class: p.class,
                orig_dims: [p.orig_w, p.orig_h],
                orig_bytes: p.orig_bytes,
                effective_dpi: (p.effective_dpi * 10.0).round() / 10.0,
                chosen_codec: c.label.clone(),
                new_bytes: c.bytes,
                local_ssimulacra2: (c.score * 100.0).round() / 100.0,
            }
        })
        .collect();

    let output_bytes = final_bytes.len() as u64;
    let output_sha256 = sha256_bytes(&final_bytes);
    if !opts.dry_run
        && let Some(out_path) = opts.output
    {
        write_atomic(out_path, &final_bytes)?;
    }
    let savings_pct =
        ((1.0 - (output_bytes as f64 / input_bytes as f64)) * 10_000.0).round() / 100.0;

    Ok(OptReceipt {
        ok: true,
        op: "compress",
        input: opts.input.display().to_string(),
        output: opts.output.map(|p| p.display().to_string()),
        dry_run: opts.dry_run,
        input_bytes,
        output_bytes,
        savings_pct,
        input_sha256,
        output_sha256,
        target_bytes: opts.target_bytes,
        min_ssimulacra2_floor: opts.min_ssimulacra2,
        worst_page_ssimulacra2: worst_ssim2,
        page_ssimulacra2: page_ssim2,
        worst_page_ssim: worst_ssim,
        page_ssims,
        deduplicated_images,
        mrc_pages,
        flate_recompressed_streams,
        text_preserved: true,
        images: image_reports,
        warnings,
    })
}
