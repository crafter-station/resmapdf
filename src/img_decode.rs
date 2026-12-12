use std::collections::{HashMap, HashSet};

use fax::decoder::{decode_g3, decode_g4, pels};
use fax::encoder::Encoder as FaxEncoder;
use fax::{Color as FaxColor, VecWriter};
use image::{DynamicImage, GrayImage, RgbImage};
use jpeg_encoder::{
    ColorType as JpegColorType, Encoder as JpegEnc, QuantizationTableType, SamplingFactor,
};
use libdeflater::{CompressionLvl, Compressor};
use qpdf::{
    QPdf, QPdfArray, QPdfDictionary, QPdfObject, QPdfObjectLike, QPdfObjectType, QPdfScalar,
    QPdfStream, StreamDecodeLevel,
};
use ssimulacra2::{ColorPrimaries, Rgb as SsimRgb, TransferCharacteristic, compute_frame_ssimulacra2};

use crate::error::{ResmaError, ResmaResult};
use crate::inspect::{describe_colorspace, describe_filter, dict_i64, dict_u32};
use crate::struct_opt::get_effective_resources;

pub struct CcittParams {
    pub k: i64,
    pub columns: u32,
    pub rows: u32,
    pub black_is_1: bool,
}

pub struct ExtractedJob {
    pub obj_id: u32,
    pub obj_gen: u32,
    pub width: u32,
    pub height: u32,
    pub bpc: i64,
    pub cs: String,
    pub filter: String,
    pub orig_bytes: usize,
    pub raw_data: Vec<u8>,
    pub decoded_data: Option<Vec<u8>>,
    pub palette_rgb: Option<Vec<u8>>,
    pub ccitt: Option<CcittParams>,
    pub has_smask: bool,
    pub is_smask: bool,
    pub invert_cmyk: bool,
    pub rendered_inches: (f64, f64),
}

pub fn extract_all_image_jobs(
    pdf: &QPdf,
    ctm_sizes: &HashMap<u32, (f64, f64)>,
) -> ResmaResult<Vec<ExtractedJob>> {
    let pages = pdf
        .get_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed reading pages: {e}")))?;
    let mut visited_forms = HashSet::new();
    let mut visited_imgs = HashSet::new();
    let mut jobs = Vec::new();
    for page_dict in &pages {
        if let Some(res) = get_effective_resources(page_dict) {
            walk_extract_jobs(
                &res,
                ctm_sizes,
                &mut visited_forms,
                &mut visited_imgs,
                &mut jobs,
            );
        }
    }
    Ok(jobs)
}

fn walk_extract_jobs(
    resources: &QPdfDictionary,
    ctm_sizes: &HashMap<u32, (f64, f64)>,
    visited_forms: &mut HashSet<u32>,
    visited_imgs: &mut HashSet<u32>,
    jobs: &mut Vec<ExtractedJob>,
) {
    if let Some(ext) = resources.get("/ExtGState")
        && ext.get_type() == QPdfObjectType::Dictionary
    {
        let edict = QPdfDictionary::from(ext);
        for k in edict.keys() {
            if let Some(gs) = edict.get(&k)
                && gs.get_type() == QPdfObjectType::Dictionary
                && let Some(sm) = QPdfDictionary::from(gs).get("/SMask")
                && sm.get_type() == QPdfObjectType::Dictionary
                && let Some(g) = QPdfDictionary::from(sm).get("/G")
                && g.get_type() == QPdfObjectType::Stream
            {
                let gst = QPdfStream::from(g);
                let gid = gst.get_id();
                if gid != 0 && visited_forms.insert(gid)
                    && let Some(sub_res) = gst.get_dictionary().get("/Resources")
                    && sub_res.get_type() == QPdfObjectType::Dictionary
                {
                    walk_extract_jobs(
                        &QPdfDictionary::from(sub_res),
                        ctm_sizes,
                        visited_forms,
                        visited_imgs,
                        jobs,
                    );
                }
            }
        }
    }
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
            Some("/Image") => {
                let id = stream.get_id();
                let parent_inches = ctm_sizes.get(&id).copied().unwrap_or((8.5, 11.0));
                if id != 0
                    && visited_imgs.insert(id)
                    && let Some(job) = extract_single_job(&stream, false, parent_inches)
                {
                    jobs.push(job);
                }
                if let Some(sm) = dict.get("/SMask")
                    && sm.get_type() == QPdfObjectType::Stream
                {
                    let sm_stream = QPdfStream::from(sm);
                    let sm_id = sm_stream.get_id();
                    if sm_id != 0
                        && visited_imgs.insert(sm_id)
                        && let Some(sm_job) = extract_single_job(&sm_stream, true, parent_inches)
                    {
                        jobs.push(sm_job);
                    }
                }
            }
            Some("/Form") => {
                let id = stream.get_id();
                if id != 0 && !visited_forms.insert(id) {
                    continue;
                }
                if let Some(sub_res) = dict.get("/Resources")
                    && sub_res.get_type() == QPdfObjectType::Dictionary
                {
                    walk_extract_jobs(
                        &QPdfDictionary::from(sub_res),
                        ctm_sizes,
                        visited_forms,
                        visited_imgs,
                        jobs,
                    );
                }
            }
            _ => {}
        }
    }
}

fn extract_single_job(
    stream: &QPdfStream,
    is_smask: bool,
    rendered_inches: (f64, f64),
) -> Option<ExtractedJob> {
    let dict = stream.get_dictionary();
    if dict.has("/ImageMask") {
        return None;
    }
    if let Some(mask) = dict.get("/Mask")
        && mask.get_type() == QPdfObjectType::Array
    {
        return None;
    }
    let width = dict_u32(&dict, "/Width")?;
    let height = dict_u32(&dict, "/Height")?;
    if width < 24 || height < 24 {
        return None;
    }
    let bpc = dict_i64(&dict, "/BitsPerComponent").unwrap_or(0);
    let cs = describe_colorspace(&dict);
    let filter = describe_filter(&dict);
    let raw_obj = stream.get_data(StreamDecodeLevel::None).ok()?;
    let orig_bytes = raw_obj.len();
    let min_bytes = if is_smask { 8_192 } else { 4_096 };
    if orig_bytes < min_bytes {
        return None;
    }

    let mut invert_cmyk = false;
    if let Some(dec) = dict.get("/Decode")
        && dec.get_type() == QPdfObjectType::Array
    {
        let arr = QPdfArray::from(dec);
        if arr.len() == 8 {
            let first = arr.get(0).map(|o| scalar_f64(&o)).unwrap_or(0.0);
            let second = arr.get(1).map(|o| scalar_f64(&o)).unwrap_or(1.0);
            if (first - 1.0).abs() < 0.01 && second.abs() < 0.01 {
                invert_cmyk = true;
            } else {
                return None;
            }
        } else {
            return None;
        }
    }

    let mut decoded_data = None;
    let mut palette_rgb = None;
    let mut ccitt = None;

    match filter.as_str() {
        "/DCTDecode" => {
            if bpc != 8
                || !matches!(
                    cs.as_str(),
                    "/DeviceGray"
                        | "/DeviceRGB"
                        | "/DeviceCMYK"
                        | "/ICCBased(1)"
                        | "/ICCBased(3)"
                        | "/ICCBased(4)"
                )
            {
                return None;
            }
        }
        "/FlateDecode" | "raw" => {
            if !matches!(bpc, 8 | 16) {
                return None;
            }
            if cs == "/Indexed" {
                if bpc != 8 {
                    return None;
                }
                palette_rgb = extract_indexed_rgb_palette(&dict);
                palette_rgb.as_ref()?;
            } else if !matches!(
                cs.as_str(),
                "/DeviceGray"
                    | "/DeviceRGB"
                    | "/DeviceCMYK"
                    | "/ICCBased(1)"
                    | "/ICCBased(3)"
                    | "/ICCBased(4)"
            ) {
                return None;
            }
            let dec = stream.get_data(StreamDecodeLevel::Generalized).ok()?;
            decoded_data = Some(dec.to_vec());
        }
        "/CCITTFaxDecode" => {
            if bpc != 1 || orig_bytes < 16_384 {
                return None;
            }
            let mut k = 0i64;
            let mut columns = width;
            let mut rows = height;
            let mut black_is_1 = false;
            if let Some(dp) = dict.get("/DecodeParms") {
                let dp_dict = match dp.get_type() {
                    QPdfObjectType::Dictionary => Some(QPdfDictionary::from(dp)),
                    QPdfObjectType::Array => QPdfArray::from(dp)
                        .get(0)
                        .filter(|o| o.get_type() == QPdfObjectType::Dictionary)
                        .map(QPdfDictionary::from),
                    _ => None,
                };
                if let Some(d) = dp_dict {
                    k = dict_i64(&d, "/K").unwrap_or(0);
                    columns = dict_u32(&d, "/Columns").unwrap_or(width);
                    rows = dict_u32(&d, "/Rows").unwrap_or(height);
                    if let Some(b1) = d.get("/BlackIs1")
                        && b1.get_type() == QPdfObjectType::Boolean
                    {
                        black_is_1 = b1.as_bool();
                    }
                }
            }
            ccitt = Some(CcittParams {
                k,
                columns,
                rows,
                black_is_1,
            });
        }
        _ => return None,
    }

    Some(ExtractedJob {
        obj_id: stream.get_id(),
        obj_gen: stream.get_generation(),
        width,
        height,
        bpc,
        cs,
        filter,
        orig_bytes,
        raw_data: raw_obj.to_vec(),
        decoded_data,
        palette_rgb,
        ccitt,
        has_smask: dict.has("/SMask"),
        is_smask,
        invert_cmyk,
        rendered_inches,
    })
}

pub fn scalar_f64(o: &QPdfObject) -> f64 {
    match o.get_type() {
        QPdfObjectType::Integer => QPdfScalar::from(o.clone()).as_i64() as f64,
        QPdfObjectType::Real => QPdfScalar::from(o.clone()).as_f64(),
        _ => 0.0,
    }
}

fn extract_indexed_rgb_palette(dict: &QPdfDictionary) -> Option<Vec<u8>> {
    let cs = dict.get("/ColorSpace")?;
    if cs.get_type() != QPdfObjectType::Array {
        return None;
    }
    let arr = QPdfArray::from(cs);
    if arr.len() < 4 {
        return None;
    }
    let base = arr.get(1)?;
    let base_ch: usize = match base.get_type() {
        QPdfObjectType::Name => match base.as_name().as_str() {
            "/DeviceGray" => 1,
            "/DeviceRGB" => 3,
            "/DeviceCMYK" => 4,
            _ => return None,
        },
        QPdfObjectType::Array => {
            let ba = QPdfArray::from(base);
            let head = ba
                .get(0)
                .filter(|o| o.get_type() == QPdfObjectType::Name)
                .map(|o| o.as_name())?;
            match head.as_str() {
                "/CalGray" => 1,
                "/CalRGB" => 3,
                "/ICCBased" => {
                    let p = ba.get(1)?;
                    if p.get_type() != QPdfObjectType::Stream {
                        return None;
                    }
                    match dict_i64(&QPdfStream::from(p).get_dictionary(), "/N") {
                        Some(1) => 1,
                        Some(3) => 3,
                        Some(4) => 4,
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    let lookup = arr.get(3)?;
    let bytes = match lookup.get_type() {
        QPdfObjectType::String => lookup.as_binary_string(),
        QPdfObjectType::Stream => QPdfStream::from(lookup)
            .get_data(StreamDecodeLevel::Generalized)
            .ok()?
            .to_vec(),
        _ => return None,
    };
    if bytes.len() < base_ch {
        return None;
    }
    match base_ch {
        3 => Some(bytes),
        1 => {
            let mut rgb = Vec::with_capacity(bytes.len() * 3);
            for &g in &bytes {
                rgb.push(g);
                rgb.push(g);
                rgb.push(g);
            }
            Some(rgb)
        }
        4 => {
            let mut rgb = Vec::with_capacity((bytes.len() / 4) * 3);
            for px in bytes.as_chunks::<4>().0 {
                let c = 255u32 - px[0] as u32;
                let m = 255u32 - px[1] as u32;
                let y = 255u32 - px[2] as u32;
                let k = 255u32 - px[3] as u32;
                rgb.push(((c * k + 127) / 255) as u8);
                rgb.push(((m * k + 127) / 255) as u8);
                rgb.push(((y * k + 127) / 255) as u8);
            }
            Some(rgb)
        }
        _ => None,
    }
}

pub fn decode_job_to_rgb(job: &ExtractedJob) -> Option<(RgbImage, u8)> {
    if let Some(ref cc) = job.ccitt {
        let mut gray = vec![255u8; (job.width as usize) * (job.height as usize)];
        let w = cc.columns.min(job.width);
        let h = job.height;
        let mut row_idx = 0usize;
        let mut on_line = |transitions: &[u32]| {
            if row_idx >= h as usize {
                return;
            }
            let base = row_idx * (job.width as usize);
            for (x, col) in pels(transitions, w).enumerate() {
                if x >= job.width as usize {
                    break;
                }
                let is_black = match col {
                    FaxColor::Black => !cc.black_is_1,
                    FaxColor::White => cc.black_is_1,
                };
                gray[base + x] = if is_black { 0 } else { 255 };
            }
            row_idx += 1;
        };
        let ok = if cc.k < 0 {
            decode_g4(
                job.raw_data.iter().copied(),
                cc.columns,
                Some(cc.rows.max(h)),
                &mut on_line,
            )
            .is_some()
        } else if cc.k == 0 {
            decode_g3(job.raw_data.iter().copied(), &mut on_line).is_some()
        } else {
            false
        };
        if !ok || row_idx == 0 {
            return None;
        }
        let gimg = GrayImage::from_raw(job.width, job.height, gray)?;
        return Some((DynamicImage::ImageLuma8(gimg).to_rgb8(), 1));
    }

    if job.filter == "/DCTDecode" {
        if matches!(job.cs.as_str(), "/DeviceCMYK" | "/ICCBased(4)") {
            return decode_cmyk_jpeg_to_rgb(&job.raw_data, job.invert_cmyk).map(|rgb| (rgb, 3));
        }
        let img = image::load_from_memory_with_format(&job.raw_data, image::ImageFormat::Jpeg).ok()?;
        let rgb = img.to_rgb8();
        let out_ch = if matches!(job.cs.as_str(), "/DeviceGray" | "/ICCBased(1)") || job.is_smask {
            1
        } else {
            3
        };
        return Some((rgb, out_ch));
    }

    let bytes = job.decoded_data.as_ref()?;
    let px_count = (job.width as usize).checked_mul(job.height as usize)?;

    if let Some(ref pal) = job.palette_rgb {
        if bytes.len() < px_count {
            return None;
        }
        let mut rgb = Vec::with_capacity(px_count * 3);
        let max_idx = (pal.len() / 3).saturating_sub(1);
        for &idx in &bytes[..px_count] {
            let i = (idx as usize).min(max_idx) * 3;
            rgb.push(pal[i]);
            rgb.push(pal[i + 1]);
            rgb.push(pal[i + 2]);
        }
        return Some((RgbImage::from_raw(job.width, job.height, rgb)?, 3));
    }

    let src_ch: usize = match job.cs.as_str() {
        "/DeviceGray" | "/ICCBased(1)" => 1,
        "/DeviceRGB" | "/ICCBased(3)" => 3,
        "/DeviceCMYK" | "/ICCBased(4)" => 4,
        _ => return None,
    };
    let bytes_per_sample = if job.bpc == 16 { 2 } else { 1 };
    let expected = px_count.checked_mul(src_ch)?.checked_mul(bytes_per_sample)?;
    if bytes.len() < expected {
        return None;
    }

    let to_u8 = |idx: usize| -> u8 {
        if bytes_per_sample == 2 {
            bytes[idx * 2]
        } else {
            bytes[idx]
        }
    };

    match src_ch {
        1 => {
            let mut g = Vec::with_capacity(px_count);
            for i in 0..px_count {
                g.push(to_u8(i));
            }
            let gimg = GrayImage::from_raw(job.width, job.height, g)?;
            Some((DynamicImage::ImageLuma8(gimg).to_rgb8(), 1))
        }
        3 => {
            let mut rgb = Vec::with_capacity(px_count * 3);
            for i in 0..(px_count * 3) {
                rgb.push(to_u8(i));
            }
            Some((RgbImage::from_raw(job.width, job.height, rgb)?, 3))
        }
        4 => {
            let mut rgb = Vec::with_capacity(px_count * 3);
            for i in 0..px_count {
                let mut c = to_u8(i * 4) as f32 / 255.0;
                let mut m = to_u8(i * 4 + 1) as f32 / 255.0;
                let mut y = to_u8(i * 4 + 2) as f32 / 255.0;
                let mut k = to_u8(i * 4 + 3) as f32 / 255.0;
                if job.invert_cmyk {
                    c = 1.0 - c;
                    m = 1.0 - m;
                    y = 1.0 - y;
                    k = 1.0 - k;
                }
                let r = ((1.0 - c) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                let g = ((1.0 - m) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                let b = ((1.0 - y) * (1.0 - k) * 255.0).round().clamp(0.0, 255.0) as u8;
                rgb.push(r);
                rgb.push(g);
                rgb.push(b);
            }
            Some((RgbImage::from_raw(job.width, job.height, rgb)?, 3))
        }
        _ => None,
    }
}

fn decode_cmyk_jpeg_to_rgb(raw: &[u8], invert_cmyk: bool) -> Option<RgbImage> {
    if invert_cmyk {
        return image::load_from_memory_with_format(raw, image::ImageFormat::Jpeg)
            .ok()
            .map(|i| i.to_rgb8());
    }
    let opts = zune_jpeg::zune_core::options::DecoderOptions::default()
        .jpeg_set_out_colorspace(zune_jpeg::zune_core::colorspace::ColorSpace::CMYK);
    let mut dec = zune_jpeg::JpegDecoder::new_with_options(std::io::Cursor::new(raw), opts);
    if let Ok(cmyk) = dec.decode()
        && let Some(info) = dec.info()
    {
        let (w, h) = (info.width as u32, info.height as u32);
        if cmyk.len() >= (w as usize) * (h as usize) * 4 {
            let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
            for px in cmyk.as_chunks::<4>().0 {
                let c = 255u32 - px[0] as u32;
                let m = 255u32 - px[1] as u32;
                let y = 255u32 - px[2] as u32;
                let k = 255u32 - px[3] as u32;
                rgb.push(((c * k + 127) / 255) as u8);
                rgb.push(((m * k + 127) / 255) as u8);
                rgb.push(((y * k + 127) / 255) as u8);
            }
            return RgbImage::from_raw(w, h, rgb);
        }
    }
    None
}

pub fn encode_sota_jpeg_rgb(
    img: &RgbImage,
    quality: u8,
    sampling: SamplingFactor,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = JpegEnc::new(&mut out, quality);
    enc.set_quantization_tables(
        QuantizationTableType::ImageMagick,
        QuantizationTableType::ImageMagick,
    );
    enc.set_sampling_factor(sampling);
    enc.set_optimized_huffman_tables(true);
    enc.set_progressive(true);
    enc.encode(
        img.as_raw(),
        img.width() as u16,
        img.height() as u16,
        JpegColorType::Rgb,
    )
    .map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn encode_sota_jpeg_gray(img: &GrayImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = JpegEnc::new(&mut out, quality);
    enc.set_quantization_tables(
        QuantizationTableType::ImageMagick,
        QuantizationTableType::ImageMagick,
    );
    enc.set_optimized_huffman_tables(true);
    enc.set_progressive(true);
    enc.encode(
        img.as_raw(),
        img.width() as u16,
        img.height() as u16,
        JpegColorType::Luma,
    )
    .map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn encode_ccitt_g4_from_gray(gray: &GrayImage, thresh: u8) -> Option<Vec<u8>> {
    let (w, h) = (gray.width() as usize, gray.height() as usize);
    let raw = gray.as_raw();
    let mut enc = FaxEncoder::new(VecWriter::new());
    for y in 0..h {
        let row = &raw[(y * w)..((y + 1) * w)];
        enc.encode_line(
            row.iter()
                .map(|&v| if v < thresh { FaxColor::Black } else { FaxColor::White }),
            w as u32,
        )
        .ok()?;
    }
    Some(enc.finish().ok()?.finish())
}

pub fn compress_zlib_max(data: &[u8]) -> Vec<u8> {
    let lvl = if data.len() > 2_000_000 {
        CompressionLvl::new(6).unwrap_or_else(|_| CompressionLvl::default())
    } else if data.len() > 512_000 {
        CompressionLvl::new(9).unwrap_or_else(|_| CompressionLvl::default())
    } else {
        CompressionLvl::best()
    };
    let mut comp = Compressor::new(lvl);
    let max_sz = comp.zlib_compress_bound(data.len());
    let mut out = vec![0u8; max_sz];
    match comp.zlib_compress(data, &mut out) {
        Ok(n) => {
            out.truncate(n);
            out
        }
        Err(_) => data.to_vec(),
    }
}

pub fn ssimulacra2_rgb(a: &RgbImage, b: &RgbImage) -> Result<f64, String> {
    let (w, h) = (a.width() as usize, a.height() as usize);
    if w < 8 || h < 8 || w != b.width() as usize || h != b.height() as usize {
        return Err("invalid image dims for ssimulacra2".to_string());
    }
    let to_vec = |img: &RgbImage| -> Vec<[f32; 3]> {
        img.pixels()
            .map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0])
            .collect()
    };
    let ra = SsimRgb::new(
        to_vec(a),
        w,
        h,
        TransferCharacteristic::SRGB,
        ColorPrimaries::BT709,
    )
    .map_err(|e| format!("{e:?}"))?;
    let rb = SsimRgb::new(
        to_vec(b),
        w,
        h,
        TransferCharacteristic::SRGB,
        ColorPrimaries::BT709,
    )
    .map_err(|e| format!("{e:?}"))?;
    compute_frame_ssimulacra2(ra, rb).map_err(|e| e.to_string())
}
