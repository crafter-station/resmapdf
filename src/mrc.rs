use fax::encoder::Encoder as FaxEncoder;
use fax::{Color as FaxColor, VecWriter};
use image::imageops::FilterType;
use image::{DynamicImage, Rgb, RgbImage};
use jpeg_encoder::SamplingFactor;

use crate::img_decode::{compress_zlib_max, encode_sota_jpeg_rgb};

pub struct MrcOutput {
    pub bg_jpeg: Vec<u8>,
    pub bg_w: u32,
    pub bg_h: u32,
    pub fg_jpeg: Vec<u8>,
    pub fg_w: u32,
    pub fg_h: u32,
    pub mask_data: Vec<u8>,
    pub mask_is_ccitt: bool,
    pub mask_w: u32,
    pub mask_h: u32,
}

impl MrcOutput {
    pub fn total_bytes(&self) -> usize {
        self.bg_jpeg.len() + self.fg_jpeg.len() + self.mask_data.len() + 380
    }
}

pub fn encode_mrc_3layer_region_aware(
    orig: &RgbImage,
    effective_dpi: f64,
    target_mask_dpi: f64,
    layer_quality: u8,
    eval_w: u32,
    eval_h: u32,
) -> Option<(MrcOutput, RgbImage)> {
    let scale = (target_mask_dpi / effective_dpi).min(1.0);
    let mw = ((orig.width() as f64 * scale).round() as u32).max(64);
    let mh = ((orig.height() as f64 * scale).round() as u32).max(64);
    let work = if mw < orig.width() || mh < orig.height() {
        DynamicImage::ImageRgb8(orig.clone())
            .resize_exact(mw, mh, FilterType::Lanczos3)
            .to_rgb8()
    } else {
        orig.clone()
    };

    let (w, h) = (work.width() as usize, work.height() as usize);
    let bw_coarse = (w / 12).max(16);
    let bh_coarse = (h / 12).max(16);
    let mut coarse = DynamicImage::ImageRgb8(work.clone())
        .resize_exact(bw_coarse as u32, bh_coarse as u32, FilterType::Triangle)
        .to_rgb8();

    for _ in 0..2 {
        let prev = coarse.clone();
        for y in 0..bh_coarse {
            for x in 0..bw_coarse {
                let mut best_luma = -1.0f32;
                let mut best_px = *prev.get_pixel(x as u32, y as u32);
                for dy in -1i32..=1 {
                    let ny = (y as i32 + dy).clamp(0, bh_coarse as i32 - 1) as u32;
                    for dx in -1i32..=1 {
                        let nx = (x as i32 + dx).clamp(0, bw_coarse as i32 - 1) as u32;
                        let p = *prev.get_pixel(nx, ny);
                        let l = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
                        if l > best_luma {
                            best_luma = l;
                            best_px = p;
                        }
                    }
                }
                coarse.put_pixel(x as u32, y as u32, best_px);
            }
        }
    }

    let bg_est = DynamicImage::ImageRgb8(coarse)
        .resize_exact(w as u32, h as u32, FilterType::Triangle)
        .to_rgb8();
    let work_raw = work.as_raw();
    let bg_raw = bg_est.as_raw();

    // Compute global page paper color (85th percentile RGB) so embedded photographs
    // are detected uniformly across both their edges and interior!
    let mut rs = Vec::with_capacity((w / 8) * (h / 8) + 1);
    let mut gs = Vec::with_capacity((w / 8) * (h / 8) + 1);
    let mut bs = Vec::with_capacity((w / 8) * (h / 8) + 1);
    for y in (0..h).step_by(8) {
        for x in (0..w).step_by(8) {
            let p = (y * w + x) * 3;
            rs.push(work_raw[p]);
            gs.push(work_raw[p + 1]);
            bs.push(work_raw[p + 2]);
        }
    }
    rs.sort_unstable();
    gs.sort_unstable();
    bs.sort_unstable();
    let p_idx = (rs.len() * 85) / 100;
    let paper_r = rs[p_idx] as f32;
    let paper_g = gs[p_idx] as f32;
    let paper_b = bs[p_idx] as f32;
    let paper_luma = 0.299 * paper_r + 0.587 * paper_g + 0.114 * paper_b;

    let tile = 24usize;
    let tx_n = w.div_ceil(tile);
    let ty_n = h.div_ceil(tile);
    let mut is_photo_tile = vec![false; tx_n * ty_n];

    for ty in 0..ty_n {
        let y0 = ty * tile;
        let y1 = (y0 + tile).min(h);
        for tx in 0..tx_n {
            let x0 = tx * tile;
            let x1 = (x0 + tile).min(w);
            let (mut n_px, mut n_np, mut n_mid, mut n_col) = (0usize, 0usize, 0usize, 0usize);
            for y in (y0..y1).step_by(2) {
                for x in (x0..x1).step_by(2) {
                    let p = (y * w + x) * 3;
                    let (r, g, b) = (work_raw[p] as f32, work_raw[p + 1] as f32, work_raw[p + 2] as f32);
                    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                    let d = (paper_luma - luma)
                        .abs()
                        .max((r - paper_r).abs())
                        .max((g - paper_g).abs())
                        .max((b - paper_b).abs());
                    if d > 26.0 {
                        n_np += 1;
                    }
                    if luma > 35.0 && luma < 215.0 {
                        n_mid += 1;
                    }
                    if r.max(g).max(b) - r.min(g).min(b) > 22.0 && luma > 25.0 && luma < 225.0 {
                        n_col += 1;
                    }
                    n_px += 1;
                }
            }
            if n_px > 0 {
                let np_f = n_np as f32 / n_px as f32;
                let mid_f = n_mid as f32 / n_px as f32;
                let col_f = n_col as f32 / n_px as f32;
                if np_f > 0.55 && (mid_f > 0.45 || col_f > 0.45) {
                    is_photo_tile[ty * tx_n + tx] = true;
                }
            }
        }
    }

    let mut confirmed_photo = vec![false; tx_n * ty_n];
    for ty in 0..ty_n {
        for tx in 0..tx_n {
            if !is_photo_tile[ty * tx_n + tx] {
                continue;
            }
            let mut adj = 0u8;
            for dy in -1i32..=1 {
                let ny = ty as i32 + dy;
                if ny < 0 || ny >= ty_n as i32 {
                    continue;
                }
                for dx in -1i32..=1 {
                    let nx = tx as i32 + dx;
                    if nx < 0 || nx >= tx_n as i32 || (dx == 0 && dy == 0) {
                        continue;
                    }
                    if is_photo_tile[(ny as usize) * tx_n + (nx as usize)] {
                        adj += 1;
                    }
                }
            }
            if adj >= 3 {
                confirmed_photo[ty * tx_n + tx] = true;
            }
        }
    }

    // Fill connected-component bounding boxes of confirmed photo clusters (+1 tile border)
    // so rectangular embedded photographs never suffer 1-2px tile-boundary mask seams!
    let mut photo_zone = vec![false; tx_n * ty_n];
    let mut visited_pt = vec![false; tx_n * ty_n];
    let mut queue = Vec::new();
    for sy in 0..ty_n {
        for sx in 0..tx_n {
            let sidx = sy * tx_n + sx;
            if !confirmed_photo[sidx] || visited_pt[sidx] {
                continue;
            }
            visited_pt[sidx] = true;
            queue.clear();
            queue.push((sx, sy));
            let (mut min_x, mut max_x, mut min_y, mut max_y) = (sx, sx, sy, sy);
            let mut head = 0usize;
            while head < queue.len() {
                let (cx, cy) = queue[head];
                head += 1;
                min_x = min_x.min(cx);
                max_x = max_x.max(cx);
                min_y = min_y.min(cy);
                max_y = max_y.max(cy);
                for dy in -1i32..=1 {
                    let ny = cy as i32 + dy;
                    if ny < 0 || ny >= ty_n as i32 {
                        continue;
                    }
                    for dx in -1i32..=1 {
                        let nx = cx as i32 + dx;
                        if nx < 0 || nx >= tx_n as i32 {
                            continue;
                        }
                        let nidx = (ny as usize) * tx_n + (nx as usize);
                        if confirmed_photo[nidx] && !visited_pt[nidx] {
                            visited_pt[nidx] = true;
                            queue.push((nx as usize, ny as usize));
                        }
                    }
                }
            }
            let x0 = min_x.saturating_sub(1);
            let x1 = (max_x + 1).min(tx_n - 1);
            let y0 = min_y.saturating_sub(1);
            let y1 = (max_y + 1).min(ty_n - 1);
            for py in y0..=y1 {
                for px in x0..=x1 {
                    photo_zone[py * tx_n + px] = true;
                }
            }
        }
    }

    let has_embedded_photo = photo_zone.iter().any(|&v| v);
    let mut mask = vec![false; w * h];
    let mut fg_count = 0usize;

    for y in 0..h {
        let ty = y / tile;
        for x in 0..w {
            if photo_zone[ty * tx_n + (x / tile)] {
                continue;
            }
            let i = y * w + x;
            let idx = i * 3;
            let (r, g, b) = (work_raw[idx] as f32, work_raw[idx + 1] as f32, work_raw[idx + 2] as f32);
            let (br, bg_c, bb) = (bg_raw[idx] as f32, bg_raw[idx + 1] as f32, bg_raw[idx + 2] as f32);
            let luma = 0.299 * r + 0.587 * g + 0.114 * b;
            let bg_luma = 0.299 * br + 0.587 * bg_c + 0.114 * bb;
            let luma_drop = bg_luma - luma;
            let chroma_dist = (r - br).abs().max((g - bg_c).abs()).max((b - bb).abs());
            if luma_drop > 36.0 || chroma_dist > 46.0 {
                mask[i] = true;
                fg_count += 1;
            }
        }
    }

    if fg_count == 0 || fg_count > (w * h * 65) / 100 {
        return None;
    }

    let mut clean_mask = mask.clone();
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let i = y * w + x;
            if mask[i] {
                let mut neighbors = 0u8;
                for dy in -1isize..=1 {
                    for dx in -1isize..=1 {
                        if (dx != 0 || dy != 0)
                            && mask[((y as isize + dy) as usize) * w + ((x as isize + dx) as usize)]
                        {
                            neighbors += 1;
                        }
                    }
                }
                if neighbors == 0 {
                    clean_mask[i] = false;
                }
            }
        }
    }
    let mask = clean_mask;

    let bg_sub = if has_embedded_photo { 2usize } else { 3usize };
    let fg_sub = 3usize;
    let bg_w = (w / bg_sub).max(32);
    let bg_h = (h / bg_sub).max(32);
    let fg_w = (w / fg_sub).max(32);
    let fg_h = (h / fg_sub).max(32);

    let mut bg_layer = RgbImage::new(bg_w as u32, bg_h as u32);
    for ly in 0..bg_h {
        let y0 = (ly * h) / bg_h;
        let y1 = (((ly + 1) * h) / bg_h).min(h);
        for lx in 0..bg_w {
            let x0 = (lx * w) / bg_w;
            let x1 = (((lx + 1) * w) / bg_w).min(w);
            let (mut bgr, mut bgg, mut bgb, mut bgn) = (0u64, 0u64, 0u64, 0u64);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = y * w + x;
                    if !mask[i] {
                        let p = i * 3;
                        bgr += work_raw[p] as u64;
                        bgg += work_raw[p + 1] as u64;
                        bgb += work_raw[p + 2] as u64;
                        bgn += 1;
                    }
                }
            }
            if let (Some(r), Some(g), Some(b)) = (
                bgr.checked_div(bgn),
                bgg.checked_div(bgn),
                bgb.checked_div(bgn),
            ) {
                bg_layer.put_pixel(lx as u32, ly as u32, Rgb([r as u8, g as u8, b as u8]));
            } else {
                let cx = ((x0 + x1) / 2).min(w - 1) as u32;
                let cy = ((y0 + y1) / 2).min(h - 1) as u32;
                bg_layer.put_pixel(lx as u32, ly as u32, *bg_est.get_pixel(cx, cy));
            }
        }
    }

    let mut fg_layer = RgbImage::new(fg_w as u32, fg_h as u32);
    let mut known = vec![false; fg_w * fg_h];
    for ly in 0..fg_h {
        let y0 = (ly * h) / fg_h;
        let y1 = (((ly + 1) * h) / fg_h).min(h);
        for lx in 0..fg_w {
            let x0 = (lx * w) / fg_w;
            let x1 = (((lx + 1) * w) / fg_w).min(w);
            let (mut fgr, mut fgg, mut fgb, mut fgn) = (0u64, 0u64, 0u64, 0u64);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = y * w + x;
                    if mask[i] {
                        let p = i * 3;
                        fgr += work_raw[p] as u64;
                        fgg += work_raw[p + 1] as u64;
                        fgb += work_raw[p + 2] as u64;
                        fgn += 1;
                    }
                }
            }
            if let (Some(r), Some(g), Some(b)) = (
                fgr.checked_div(fgn),
                fgg.checked_div(fgn),
                fgb.checked_div(fgn),
            ) {
                fg_layer.put_pixel(lx as u32, ly as u32, Rgb([r as u8, g as u8, b as u8]));
                known[ly * fg_w + lx] = true;
            }
        }
    }

    for _ in 0..8 {
        let prev = fg_layer.clone();
        let prev_known = known.clone();
        let mut filled_any = false;
        for ly in 0..fg_h {
            for lx in 0..fg_w {
                if prev_known[ly * fg_w + lx] {
                    continue;
                }
                let (mut sr, mut sg, mut sb, mut cnt) = (0u64, 0u64, 0u64, 0u64);
                for dy in -1i32..=1 {
                    let ny = ly as i32 + dy;
                    if ny < 0 || ny >= fg_h as i32 {
                        continue;
                    }
                    for dx in -1i32..=1 {
                        let nx = lx as i32 + dx;
                        if nx < 0 || nx >= fg_w as i32 {
                            continue;
                        }
                        if prev_known[(ny as usize) * fg_w + (nx as usize)] {
                            let p = prev.get_pixel(nx as u32, ny as u32);
                            sr += p[0] as u64;
                            sg += p[1] as u64;
                            sb += p[2] as u64;
                            cnt += 1;
                        }
                    }
                }
                if let (Some(r), Some(g), Some(b)) = (
                    sr.checked_div(cnt),
                    sg.checked_div(cnt),
                    sb.checked_div(cnt),
                ) {
                    fg_layer.put_pixel(lx as u32, ly as u32, Rgb([r as u8, g as u8, b as u8]));
                    known[ly * fg_w + lx] = true;
                    filled_any = true;
                }
            }
        }
        if !filled_any {
            break;
        }
    }
    for ly in 0..fg_h {
        for lx in 0..fg_w {
            if !known[ly * fg_w + lx] {
                fg_layer.put_pixel(lx as u32, ly as u32, Rgb([25, 25, 28]));
            }
        }
    }

    let bg_q = if has_embedded_photo {
        (layer_quality + 14).min(80)
    } else {
        layer_quality
    };
    let bg_jpeg = encode_sota_jpeg_rgb(&bg_layer, bg_q, SamplingFactor::R_4_2_0).ok()?;
    let fg_jpeg = encode_sota_jpeg_rgb(&fg_layer, layer_quality, SamplingFactor::R_4_2_0).ok()?;

    let mut fax_enc = FaxEncoder::new(VecWriter::new());
    for y in 0..h {
        let row = &mask[(y * w)..((y + 1) * w)];
        fax_enc
            .encode_line(
                row.iter()
                    .map(|&is_fg| if is_fg { FaxColor::Black } else { FaxColor::White }),
                w as u32,
            )
            .ok()?;
    }
    let ccitt_bytes = fax_enc.finish().ok()?.finish();

    let row_bytes = w.div_ceil(8);
    let mut packed_1bit = vec![0u8; row_bytes * h];
    for y in 0..h {
        for x in 0..w {
            if !mask[y * w + x] {
                packed_1bit[y * row_bytes + (x / 8)] |= 1 << (7 - (x % 8));
            }
        }
    }
    let flate_bytes = compress_zlib_max(&packed_1bit);

    let (mask_data, mask_is_ccitt) = if ccitt_bytes.len() <= flate_bytes.len() {
        (ccitt_bytes, true)
    } else {
        (flate_bytes, false)
    };

    let bg_dec = image::load_from_memory_with_format(&bg_jpeg, image::ImageFormat::Jpeg)
        .ok()?
        .resize_exact(w as u32, h as u32, FilterType::Triangle)
        .to_rgb8();
    let fg_dec = image::load_from_memory_with_format(&fg_jpeg, image::ImageFormat::Jpeg)
        .ok()?
        .resize_exact(w as u32, h as u32, FilterType::Triangle)
        .to_rgb8();

    let mut recon = RgbImage::new(w as u32, h as u32);
    let bg_d = bg_dec.as_raw();
    let fg_d = fg_dec.as_raw();
    let recon_raw = recon.as_mut();
    for (i, &is_fg) in mask.iter().enumerate().take(w * h) {
        let p = i * 3;
        if is_fg {
            recon_raw[p..p + 3].copy_from_slice(&fg_d[p..p + 3]);
        } else {
            recon_raw[p..p + 3].copy_from_slice(&bg_d[p..p + 3]);
        }
    }
    let recon_eval = DynamicImage::ImageRgb8(recon)
        .resize_exact(eval_w, eval_h, FilterType::Triangle)
        .to_rgb8();

    Some((
        MrcOutput {
            bg_jpeg,
            bg_w: bg_w as u32,
            bg_h: bg_h as u32,
            fg_jpeg,
            fg_w: fg_w as u32,
            fg_h: fg_h as u32,
            mask_data,
            mask_is_ccitt,
            mask_w: w as u32,
            mask_h: h as u32,
        },
        recon_eval,
    ))
}
