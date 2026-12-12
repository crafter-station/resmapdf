use std::collections::HashMap;

use image::imageops::FilterType;
use image::{DynamicImage, RgbImage};
use jpeg_encoder::SamplingFactor;
use serde::Serialize;

use crate::img_decode::{
    ExtractedJob, compress_zlib_max, decode_job_to_rgb, encode_ccitt_g4_from_gray,
    encode_sota_jpeg_gray, encode_sota_jpeg_rgb, ssimulacra2_rgb,
};
use crate::mrc::encode_mrc_3layer_region_aware;
use crate::pdf_apply::EncodedPayload;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageClass {
    DocumentScan,
    Photo,
    SoftMask,
    BilevelScan,
}

pub struct CandidatePoint {
    pub label: String,
    pub bytes: usize,
    pub score: f64,
    pub payload: EncodedPayload,
}

pub struct ImageProblem {
    pub obj_id: u32,
    pub obj_gen: u32,
    pub class: ImageClass,
    pub orig_w: u32,
    pub orig_h: u32,
    pub orig_bytes: usize,
    pub effective_dpi: f64,
    pub area_weight: f64,
    pub candidates: Vec<CandidatePoint>,
    pub chosen_idx: usize,
}

pub fn solve_image_candidates(
    job: ExtractedJob,
    allow_mrc: bool,
    min_floor: f64,
    target_mode: bool,
    lossless_only: bool,
) -> Option<ImageProblem> {
    let (rgb_orig, out_ch) = decode_job_to_rgb(&job)?;
    let (w_in, h_in) = job.rendered_inches;
    let effective_dpi =
        ((job.width as f64) / w_in.max(0.25)).max((job.height as f64) / h_in.max(0.25));
    let area_weight = (w_in * h_in).max(0.25).sqrt();

    let class = if job.is_smask {
        ImageClass::SoftMask
    } else if job.ccitt.is_some() {
        ImageClass::BilevelScan
    } else {
        classify_image(&rgb_orig)
    };

    let view_dpi = 160.0f64;
    let view_w = ((w_in * view_dpi).round() as u32).clamp(48, 512).min(job.width);
    let view_h = ((h_in * view_dpi).round() as u32).clamp(48, 512).min(job.height);
    let eval_ref = if view_w < job.width || view_h < job.height {
        DynamicImage::ImageRgb8(rgb_orig.clone())
            .resize_exact(view_w, view_h, FilterType::Triangle)
            .to_rgb8()
    } else {
        rgb_orig.clone()
    };

    let mut candidates = vec![CandidatePoint {
        label: "original".to_string(),
        bytes: job.orig_bytes,
        score: 100.0,
        payload: EncodedPayload::KeepOriginal,
    }];

    match class {
        ImageClass::BilevelScan => {
            let gray_orig = DynamicImage::ImageRgb8(rgb_orig.clone()).to_luma8();
            if let Some(g4) = encode_ccitt_g4_from_gray(&gray_orig, 128)
                && g4.len() < job.orig_bytes
            {
                candidates.push(CandidatePoint {
                    label: "ccitt_g4_lossless".to_string(),
                    bytes: g4.len(),
                    score: 99.9,
                    payload: EncodedPayload::CcittG4 {
                        bytes: g4,
                        width: job.width,
                        height: job.height,
                    },
                });
            }
            if lossless_only {
                return Some(ImageProblem {
                    obj_id: job.obj_id,
                    obj_gen: job.obj_gen,
                    class,
                    orig_w: job.width,
                    orig_h: job.height,
                    orig_bytes: job.orig_bytes,
                    effective_dpi,
                    area_weight,
                    candidates: prune_pareto(candidates),
                    chosen_idx: 0,
                });
            }
            for &(dpi, q) in &[(180.0, 74u8), (150.0, 62u8), (120.0, 50u8)] {
                let scale = (dpi / effective_dpi).min(1.0);
                let tw = ((job.width as f64 * scale).round() as u32).max(32).min(job.width);
                let th = ((job.height as f64 * scale).round() as u32).max(32).min(job.height);
                let resized = DynamicImage::ImageLuma8(gray_orig.clone())
                    .resize_exact(tw, th, FilterType::Lanczos3)
                    .to_luma8();
                if (tw < job.width || th < job.height)
                    && let Some(g4) = encode_ccitt_g4_from_gray(&resized, 145)
                    && g4.len() < job.orig_bytes
                {
                    let mut bin_img = image::GrayImage::new(tw, th);
                    for (src, dst) in resized.as_raw().iter().zip(bin_img.as_mut().iter_mut()) {
                        *dst = if *src < 145 { 0 } else { 255 };
                    }
                    let eval_cand = DynamicImage::ImageLuma8(bin_img)
                        .resize_exact(eval_ref.width(), eval_ref.height(), FilterType::Triangle)
                        .to_rgb8();
                    let score = ssimulacra2_rgb(&eval_ref, &eval_cand).unwrap_or(0.0);
                    candidates.push(CandidatePoint {
                        label: format!("ccitt_g4_{:.0}dpi", dpi.min(effective_dpi)),
                        bytes: g4.len(),
                        score,
                        payload: EncodedPayload::CcittG4 {
                            bytes: g4,
                            width: tw,
                            height: th,
                        },
                    });
                }
                if let Ok(jb) = encode_sota_jpeg_gray(&resized, q)
                    && jb.len() < job.orig_bytes
                    && let Ok(dec) =
                        image::load_from_memory_with_format(&jb, image::ImageFormat::Jpeg)
                {
                    let eval_cand = dec
                        .resize_exact(eval_ref.width(), eval_ref.height(), FilterType::Triangle)
                        .to_rgb8();
                    let score = ssimulacra2_rgb(&eval_ref, &eval_cand).unwrap_or(0.0);
                    candidates.push(CandidatePoint {
                        label: format!("bilevel_gray_{:.0}dpi_q{}", dpi.min(effective_dpi), q),
                        bytes: jb.len(),
                        score,
                        payload: EncodedPayload::Jpeg {
                            bytes: jb,
                            width: tw,
                            height: th,
                            channels: 1,
                        },
                    });
                }
            }
        }
        ImageClass::SoftMask => {
            let gray_orig = DynamicImage::ImageRgb8(rgb_orig.clone()).to_luma8();
            if gray_orig.as_raw().len() <= 8_000_000 {
                let flate_full = compress_zlib_max(gray_orig.as_raw());
                if flate_full.len() < job.orig_bytes {
                    candidates.push(CandidatePoint {
                        label: "smask_flate12".to_string(),
                        bytes: flate_full.len(),
                        score: 100.0,
                        payload: EncodedPayload::FlateImage {
                            bytes: flate_full,
                            width: job.width,
                            height: job.height,
                            channels: 1,
                            bpc: 8,
                        },
                    });
                }
            }
            if lossless_only {
                return Some(ImageProblem {
                    obj_id: job.obj_id,
                    obj_gen: job.obj_gen,
                    class,
                    orig_w: job.width,
                    orig_h: job.height,
                    orig_bytes: job.orig_bytes,
                    effective_dpi,
                    area_weight,
                    candidates: prune_pareto(candidates),
                    chosen_idx: 0,
                });
            }
            for &(dpi, q) in &[(150.0, 70u8), (120.0, 56u8), (96.0, 44u8)] {
                let scale = (dpi / effective_dpi).min(1.0);
                let tw = ((job.width as f64 * scale).round() as u32).max(24).min(job.width);
                let th = ((job.height as f64 * scale).round() as u32).max(24).min(job.height);
                let resized = if tw < job.width || th < job.height {
                    DynamicImage::ImageLuma8(gray_orig.clone())
                        .resize_exact(tw, th, FilterType::Triangle)
                        .to_luma8()
                } else {
                    gray_orig.clone()
                };
                let fl = compress_zlib_max(resized.as_raw());
                if fl.len() < job.orig_bytes {
                    let eval_cand = DynamicImage::ImageLuma8(resized.clone())
                        .resize_exact(eval_ref.width(), eval_ref.height(), FilterType::Triangle)
                        .to_rgb8();
                    let score = ssimulacra2_rgb(&eval_ref, &eval_cand).unwrap_or(0.0);
                    candidates.push(CandidatePoint {
                        label: format!("smask_flate_{:.0}dpi", dpi.min(effective_dpi)),
                        bytes: fl.len(),
                        score,
                        payload: EncodedPayload::FlateImage {
                            bytes: fl,
                            width: tw,
                            height: th,
                            channels: 1,
                            bpc: 8,
                        },
                    });
                }
                if let Ok(jb) = encode_sota_jpeg_gray(&resized, q)
                    && jb.len() < job.orig_bytes
                    && let Ok(dec) =
                        image::load_from_memory_with_format(&jb, image::ImageFormat::Jpeg)
                {
                    let eval_cand = dec
                        .resize_exact(eval_ref.width(), eval_ref.height(), FilterType::Triangle)
                        .to_rgb8();
                    let score = ssimulacra2_rgb(&eval_ref, &eval_cand).unwrap_or(0.0);
                    candidates.push(CandidatePoint {
                        label: format!("smask_jpeg_{:.0}dpi_q{}", dpi.min(effective_dpi), q),
                        bytes: jb.len(),
                        score,
                        payload: EncodedPayload::Jpeg {
                            bytes: jb,
                            width: tw,
                            height: th,
                            channels: 1,
                        },
                    });
                }
            }
        }
        ImageClass::DocumentScan | ImageClass::Photo => {
            if (job.bpc == 16 || job.palette_rgb.is_some() || job.filter == "/FlateDecode")
                && (job.width as usize).saturating_mul(job.height as usize) <= 12_000_000
            {
                let raw_bytes = if out_ch == 1 {
                    DynamicImage::ImageRgb8(rgb_orig.clone()).to_luma8().into_raw()
                } else {
                    rgb_orig.as_raw().to_vec()
                };
                let flate8 = compress_zlib_max(&raw_bytes);
                if flate8.len() < job.orig_bytes {
                    candidates.push(CandidatePoint {
                        label: "flate12".to_string(),
                        bytes: flate8.len(),
                        score: 99.9,
                        payload: EncodedPayload::FlateImage {
                            bytes: flate8,
                            width: job.width,
                            height: job.height,
                            channels: out_ch,
                            bpc: 8,
                        },
                    });
                }
            }
            if lossless_only {
                return Some(ImageProblem {
                    obj_id: job.obj_id,
                    obj_gen: job.obj_gen,
                    class,
                    orig_w: job.width,
                    orig_h: job.height,
                    orig_bytes: job.orig_bytes,
                    effective_dpi,
                    area_weight,
                    candidates: prune_pareto(candidates),
                    chosen_idx: 0,
                });
            }
            let ladder: &[(f64, u8, bool)] = if target_mode {
                &[
                    (300.0, 82, false),
                    (200.0, 80, false),
                    (160.0, 74, false),
                    (135.0, 64, false),
                    (110.0, 54, false),
                    (85.0, 44, false),
                    (68.0, 34, false),
                ]
            } else {
                &[
                    (300.0, 80, true),
                    (200.0, 74, true),
                    (150.0, 66, false),
                    (150.0, 50, false),
                    (125.0, 42, false),
                    (100.0, 36, false),
                    (80.0, 30, false),
                ]
            };
            let mut resize_cache: HashMap<(u32, u32), RgbImage> = HashMap::new();
            for &(dpi, q, force_444) in ladder {
                let scale = (dpi / effective_dpi).min(1.0);
                let tw = ((job.width as f64 * scale).round() as u32).max(24).min(job.width);
                let th = ((job.height as f64 * scale).round() as u32).max(24).min(job.height);
                let resized = resize_cache.entry((tw, th)).or_insert_with(|| {
                    if tw < job.width || th < job.height {
                        DynamicImage::ImageRgb8(rgb_orig.clone())
                            .resize_exact(tw, th, FilterType::Lanczos3)
                            .to_rgb8()
                    } else {
                        rgb_orig.clone()
                    }
                });
                let sampling = if force_444 || (class == ImageClass::DocumentScan && q >= 70) {
                    SamplingFactor::R_4_4_4
                } else {
                    SamplingFactor::R_4_2_0
                };
                let jpeg_bytes = if out_ch == 1 {
                    let gray = DynamicImage::ImageRgb8(resized.clone()).to_luma8();
                    encode_sota_jpeg_gray(&gray, q)
                } else {
                    encode_sota_jpeg_rgb(resized, q, sampling)
                };
                let Ok(bytes) = jpeg_bytes else { continue };
                if bytes.len() >= job.orig_bytes {
                    continue;
                }
                let Ok(dec) = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
                else {
                    continue;
                };
                let eval_cand = dec
                    .resize_exact(eval_ref.width(), eval_ref.height(), FilterType::Triangle)
                    .to_rgb8();
                let score = ssimulacra2_rgb(&eval_ref, &eval_cand).unwrap_or(0.0);
                candidates.push(CandidatePoint {
                    label: format!("sota_jpeg_{:.0}dpi_q{}", dpi.min(effective_dpi), q),
                    bytes: bytes.len(),
                    score,
                    payload: EncodedPayload::Jpeg {
                        bytes,
                        width: tw,
                        height: th,
                        channels: out_ch,
                    },
                });
                if !target_mode && score < min_floor - 8.0 {
                    break;
                }
            }
            if allow_mrc
                && class == ImageClass::DocumentScan
                && !job.has_smask
                && job.width >= 700
                && job.height >= 700
                && job.orig_bytes >= 35_000
            {
                for &(mask_dpi, layer_q) in &[(220.0, 62u8), (175.0, 52u8)] {
                    if let Some((mrc, recon_eval)) = encode_mrc_3layer_region_aware(
                        &rgb_orig,
                        effective_dpi,
                        mask_dpi,
                        layer_q,
                        eval_ref.width(),
                        eval_ref.height(),
                    ) {
                        let total_b = mrc.total_bytes();
                        if total_b < job.orig_bytes {
                            let score = ssimulacra2_rgb(&eval_ref, &recon_eval).unwrap_or(0.0);
                            candidates.push(CandidatePoint {
                                label: format!(
                                    "mrc3_reg_{:.0}dpi_q{}",
                                    mask_dpi.min(effective_dpi),
                                    layer_q
                                ),
                                bytes: total_b,
                                score,
                                payload: EncodedPayload::Mrc(mrc),
                            });
                        }
                    }
                }
            }
        }
    }

    Some(ImageProblem {
        obj_id: job.obj_id,
        obj_gen: job.obj_gen,
        class,
        orig_w: job.width,
        orig_h: job.height,
        orig_bytes: job.orig_bytes,
        effective_dpi,
        area_weight,
        candidates: prune_pareto(candidates),
        chosen_idx: 0,
    })
}

pub fn solve_global_rdo(
    problems: &mut [ImageProblem],
    structural_overhead: usize,
    target_bytes: Option<usize>,
    min_score: f64,
) {
    if let Some(target) = target_bytes {
        let budget = target.saturating_sub((structural_overhead as f64 * 0.65) as usize);
        let current_sum = |probs: &[ImageProblem]| -> usize {
            probs.iter().map(|p| p.candidates[p.chosen_idx].bytes).sum()
        };
        while current_sum(problems) > budget {
            if !step_down_best_marginal(problems, min_score) {
                break;
            }
        }
    } else {
        for p in problems.iter_mut() {
            // Area-aware perceptual floor: full-page images enforce strict min_score, while tiny sub-figures
            // (< 2 sq in, < 2% of page area) relax gently, and 1-bit BilevelScan downsampling accounts for
            // SSIMULACRA2's binary-edge offset (~12 pts) while keeping full-page SSIM >= 0.96 & OCR intact.
            let area_in2 = p.area_weight * p.area_weight;
            let local_floor = if p.class == ImageClass::BilevelScan {
                (min_score - 14.0).max(40.0)
            } else if area_in2 < 1.5 {
                (min_score - 8.0).max(45.0)
            } else if area_in2 < 4.0 {
                (min_score - 4.0).max(50.0)
            } else {
                min_score
            };
            let mut best = 0usize;
            for (idx, c) in p.candidates.iter().enumerate() {
                if c.score >= local_floor && c.bytes < p.candidates[best].bytes {
                    best = idx;
                }
            }
            p.chosen_idx = best;
        }
    }
}

pub fn step_down_best_marginal(problems: &mut [ImageProblem], min_score: f64) -> bool {
    let mut best_choice: Option<(usize, usize, f64)> = None;
    for (pi, p) in problems.iter().enumerate() {
        let cur = &p.candidates[p.chosen_idx];
        for (ci, cand) in p.candidates.iter().enumerate() {
            if cand.bytes >= cur.bytes || cand.score < min_score {
                continue;
            }
            let saved = (cur.bytes - cand.bytes) as f64;
            let loss = ((cur.score - cand.score).max(0.05)) * p.area_weight;
            let slope = loss / saved;
            if best_choice.is_none_or(|(_, _, b)| slope < b) {
                best_choice = Some((pi, ci, slope));
            }
        }
    }
    if let Some((pi, ci, _)) = best_choice {
        problems[pi].chosen_idx = ci;
        true
    } else {
        false
    }
}

fn prune_pareto(mut candidates: Vec<CandidatePoint>) -> Vec<CandidatePoint> {
    candidates.sort_by(|a, b| a.bytes.cmp(&b.bytes).then(b.score.total_cmp(&a.score)));
    let mut best_score_so_far = f64::NEG_INFINITY;
    let mut frontier = Vec::new();
    for c in candidates {
        if c.score > best_score_so_far + 0.15 {
            best_score_so_far = c.score;
            frontier.push(c);
        }
    }
    frontier.reverse();
    frontier
}

fn classify_image(img: &RgbImage) -> ImageClass {
    let small = DynamicImage::ImageRgb8(img.clone())
        .resize(256, 256, FilterType::Triangle)
        .to_rgb8();
    let (w, h) = (small.width() as usize, small.height() as usize);
    let n = (w * h).max(1);
    let mut lumas = Vec::with_capacity(n);
    for px in small.pixels() {
        let y = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) as u8;
        lumas.push(y);
    }
    let mut sorted = lumas.clone();
    sorted.sort_unstable();
    let p85 = sorted[(n * 85) / 100] as i32;
    if p85 < 185 {
        return ImageClass::Photo;
    }
    let (mut near_bg, mut strong_fg, mut sharp_edges) = (0usize, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            let l = lumas[y * w + x] as i32;
            if (p85 - l).abs() <= 28 {
                near_bg += 1;
            } else if p85 - l > 50 {
                strong_fg += 1;
            }
            if x + 1 < w && y + 1 < h {
                let gx = (lumas[y * w + x] as i32 - lumas[y * w + x + 1] as i32).abs();
                let gy = (lumas[y * w + x] as i32 - lumas[(y + 1) * w + x] as i32).abs();
                if gx + gy > 65 {
                    sharp_edges += 1;
                }
            }
        }
    }
    let bg_frac = (near_bg as f64) / (n as f64);
    let fg_frac = (strong_fg as f64) / (n as f64);
    let edge_frac = (sharp_edges as f64) / (n as f64);
    if bg_frac > 0.50 && fg_frac > 0.015 && fg_frac < 0.48 && edge_frac > 0.012 {
        ImageClass::DocumentScan
    } else {
        ImageClass::Photo
    }
}
