use std::collections::{HashMap, HashSet};
use std::path::Path;

use qpdf::{
    QPdf, QPdfArray, QPdfDictionary, QPdfObjectLike, QPdfObjectType, QPdfScalar, StreamDecodeLevel,
};
use serde::Serialize;

use crate::error::{ResmaError, ResmaResult};
use crate::io_safe::sha256_file;
use crate::pdf::{
    PdfEngine, check_file_nonempty, collect_page_image_streams, has_digital_signature,
};

#[derive(Debug, Serialize)]
pub struct InspectReport {
    pub ok: bool,
    pub path: String,
    pub sha256: String,
    pub file_bytes: u64,
    pub pdf_version: String,
    pub linearized: bool,
    pub encrypted: bool,
    pub signed: bool,
    pub page_count: usize,
    pub scanned_pages: usize,
    pub font_count: usize,
    pub byte_breakdown: ByteBreakdown,
    pub pages: Vec<PageInfo>,
    pub images: Vec<ImageInfo>,
    pub form_fields: Vec<FormFieldInfo>,
}

#[derive(Debug, Serialize)]
pub struct ByteBreakdown {
    pub images_bytes: u64,
    pub content_streams_bytes: u64,
    pub metadata_bytes: u64,
    pub other_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct PageInfo {
    pub page: usize,
    pub width_pt: f32,
    pub height_pt: f32,
    pub rotation: i32,
    pub text_chars: usize,
    pub image_count: usize,
    pub is_scanned_candidate: bool,
}

#[derive(Debug, Serialize)]
pub struct ImageInfo {
    pub obj_id: u32,
    pub pages: Vec<usize>,
    pub width: u32,
    pub height: u32,
    pub bits_per_component: i64,
    pub colorspace: String,
    pub filter: String,
    pub raw_bytes: u64,
    pub has_smask: bool,
    pub compressible: bool,
}

#[derive(Debug, Serialize)]
pub struct FormFieldInfo {
    pub name: String,
    pub field_type: String,
    pub value: Option<String>,
}

pub fn run_inspect(path: &Path) -> ResmaResult<InspectReport> {
    let file_bytes = check_file_nonempty(path)?;
    let sha256 = sha256_file(path)?;

    let qpdf_res = QPdf::read(path);
    let pdf = match qpdf_res {
        Ok(p) => p,
        Err(e) => {
            let msg = e.to_string();
            if msg.to_ascii_lowercase().contains("password") {
                return Ok(InspectReport {
                    ok: true,
                    path: path.display().to_string(),
                    sha256,
                    file_bytes,
                    pdf_version: "unknown".to_string(),
                    linearized: false,
                    encrypted: true,
                    signed: false,
                    page_count: 0,
                    scanned_pages: 0,
                    font_count: 0,
                    byte_breakdown: ByteBreakdown {
                        images_bytes: 0,
                        content_streams_bytes: 0,
                        metadata_bytes: 0,
                        other_bytes: file_bytes,
                    },
                    pages: vec![],
                    images: vec![],
                    form_fields: vec![],
                });
            }
            return Err(ResmaError::bad_input(format!(
                "failed to parse {}: {msg}",
                path.display()
            )));
        }
    };

    let encrypted = pdf.is_encrypted();
    let linearized = pdf.is_linearized();
    let pdf_version = pdf.get_pdf_version();
    let signed = has_digital_signature(&pdf);

    let mut content_streams_bytes = 0u64;
    let mut font_ids: HashSet<String> = HashSet::new();
    let qpages = pdf
        .get_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed reading pages: {e}")))?;
    for page_dict in &qpages {
        if let Ok(data) = page_dict.get_page_content_data() {
            content_streams_bytes += data.len() as u64;
        }
        if let Some(res) = page_dict.get("/Resources")
            && res.get_type() == QPdfObjectType::Dictionary
        {
            let rdict = QPdfDictionary::from(res);
            if let Some(fonts) = rdict.get("/Font")
                && fonts.get_type() == QPdfObjectType::Dictionary
            {
                let fdict = QPdfDictionary::from(fonts);
                for k in fdict.keys() {
                    if let Some(fv) = fdict.get(&k) {
                        let id = fv.get_id();
                        if id != 0 {
                            font_ids.insert(format!("obj:{id}"));
                        } else {
                            font_ids.insert(format!("name:{k}"));
                        }
                    }
                }
            }
        }
    }

    let mut metadata_bytes = 0u64;
    if let Some(root) = pdf.get_root()
        && let Some(meta) = root.get("/Metadata")
        && meta.get_type() == QPdfObjectType::Stream
    {
        let mstream = qpdf::QPdfStream::from(meta);
        if let Ok(raw) = mstream.get_data(StreamDecodeLevel::None) {
            metadata_bytes += raw.len() as u64;
        }
    }

    let mut image_map: HashMap<u32, ImageInfo> = HashMap::new();
    let mut page_img_counts: HashMap<usize, usize> = HashMap::new();
    let mut smask_ids: HashSet<u32> = HashSet::new();

    let streams = collect_page_image_streams(&pdf)?;
    for (_, stream) in &streams {
        let dict = stream.get_dictionary();
        if let Some(smask) = dict.get("/SMask")
            && smask.get_id() != 0
        {
            smask_ids.insert(smask.get_id());
        }
    }

    let mut anon_counter = 1_000_000u32;
    for (page_idx, stream) in streams {
        *page_img_counts.entry(page_idx).or_insert(0) += 1;
        let id = {
            let oid = stream.get_id();
            if oid != 0 {
                oid
            } else {
                anon_counter += 1;
                anon_counter
            }
        };
        if let Some(existing) = image_map.get_mut(&id) {
            if !existing.pages.contains(&(page_idx + 1)) {
                existing.pages.push(page_idx + 1);
            }
            continue;
        }
        let dict = stream.get_dictionary();
        let width = dict_u32(&dict, "/Width").unwrap_or(0);
        let height = dict_u32(&dict, "/Height").unwrap_or(0);
        let bpc = dict_i64(&dict, "/BitsPerComponent").unwrap_or(0);
        let colorspace = describe_colorspace(&dict);
        let filter = describe_filter(&dict);
        let raw_bytes = stream
            .get_data(StreamDecodeLevel::None)
            .map(|d| d.len() as u64)
            .unwrap_or(0);
        let has_smask = dict.has("/SMask");
        let compressible = !smask_ids.contains(&id)
            && is_compressible_image(&dict, bpc, &colorspace, &filter);

        image_map.insert(
            id,
            ImageInfo {
                obj_id: id,
                pages: vec![page_idx + 1],
                width,
                height,
                bits_per_component: bpc,
                colorspace,
                filter,
                raw_bytes,
                has_smask,
                compressible,
            },
        );
    }

    let mut images: Vec<ImageInfo> = image_map.into_values().collect();
    images.sort_by(|a, b| b.raw_bytes.cmp(&a.raw_bytes).then(a.obj_id.cmp(&b.obj_id)));
    let images_bytes: u64 = images.iter().map(|i| i.raw_bytes).sum();

    let mut form_fields = Vec::new();
    if let Some(root) = pdf.get_root()
        && let Some(acro) = root.get("/AcroForm")
        && acro.get_type() == QPdfObjectType::Dictionary
    {
        let acro_dict = QPdfDictionary::from(acro);
        if let Some(fields) = acro_dict.get("/Fields")
            && fields.get_type() == QPdfObjectType::Array
        {
            collect_form_fields(&QPdfArray::from(fields), "", None, &mut form_fields);
        }
    }

    let mut pages_out = Vec::new();
    let mut scanned_pages = 0usize;
    let page_count = qpages.len();
    if !encrypted {
        let engine = PdfEngine::load()?;
        let doc = engine.open_file(path)?;
        for (idx, p) in doc.pages().iter().enumerate() {
            let text_chars = p
                .text()
                .map(|t| t.all().chars().filter(|c| !c.is_whitespace()).count())
                .unwrap_or(0);
            let image_count = *page_img_counts.get(&idx).unwrap_or(&0);
            let is_scanned_candidate = text_chars < 20 && image_count > 0;
            if is_scanned_candidate {
                scanned_pages += 1;
            }
            let rotation = match p.rotation() {
                Ok(r) => match r {
                    pdfium_render::prelude::PdfPageRenderRotation::None => 0,
                    pdfium_render::prelude::PdfPageRenderRotation::Degrees90 => 90,
                    pdfium_render::prelude::PdfPageRenderRotation::Degrees180 => 180,
                    pdfium_render::prelude::PdfPageRenderRotation::Degrees270 => 270,
                },
                Err(_) => 0,
            };
            pages_out.push(PageInfo {
                page: idx + 1,
                width_pt: (p.width().value * 100.0).round() / 100.0,
                height_pt: (p.height().value * 100.0).round() / 100.0,
                rotation,
                text_chars,
                image_count,
                is_scanned_candidate,
            });
        }
    }

    let known = images_bytes
        .saturating_add(content_streams_bytes)
        .saturating_add(metadata_bytes);
    let other_bytes = file_bytes.saturating_sub(known);

    Ok(InspectReport {
        ok: true,
        path: path.display().to_string(),
        sha256,
        file_bytes,
        pdf_version,
        linearized,
        encrypted,
        signed,
        page_count,
        scanned_pages,
        font_count: font_ids.len(),
        byte_breakdown: ByteBreakdown {
            images_bytes,
            content_streams_bytes,
            metadata_bytes,
            other_bytes,
        },
        pages: pages_out,
        images,
        form_fields,
    })
}

fn collect_form_fields(
    arr: &QPdfArray,
    prefix: &str,
    inherited_ft: Option<&str>,
    out: &mut Vec<FormFieldInfo>,
) {
    for item in arr.iter() {
        if item.get_type() != QPdfObjectType::Dictionary {
            continue;
        }
        let d = QPdfDictionary::from(item);
        let partial = d
            .get("/T")
            .filter(|o| o.get_type() == QPdfObjectType::String)
            .map(|o| o.as_string())
            .unwrap_or_default();
        let full_name = if prefix.is_empty() {
            partial
        } else if partial.is_empty() {
            prefix.to_string()
        } else {
            format!("{prefix}.{partial}")
        };
        let ft = d
            .get("/FT")
            .filter(|o| o.get_type() == QPdfObjectType::Name)
            .map(|o| o.as_name())
            .or_else(|| inherited_ft.map(|s| s.to_string()));
        if let Some(kids) = d.get("/Kids")
            && kids.get_type() == QPdfObjectType::Array
        {
            let kids_arr = QPdfArray::from(kids);
            let mut has_named_kid = false;
            for k in kids_arr.iter() {
                if k.get_type() == QPdfObjectType::Dictionary && QPdfDictionary::from(k).has("/T") {
                    has_named_kid = true;
                    break;
                }
            }
            if has_named_kid {
                collect_form_fields(&kids_arr, &full_name, ft.as_deref(), out);
                continue;
            }
        }
        let value = d.get("/V").and_then(|v| match v.get_type() {
            QPdfObjectType::String => Some(v.as_string()),
            QPdfObjectType::Name => Some(v.as_name()),
            _ => None,
        });
        out.push(FormFieldInfo {
            name: full_name,
            field_type: ft.unwrap_or_else(|| "unknown".to_string()),
            value,
        });
    }
}

pub fn dict_i64(dict: &QPdfDictionary, key: &str) -> Option<i64> {
    let obj = dict.get(key)?;
    if obj.get_type() == QPdfObjectType::Integer {
        Some(QPdfScalar::from(obj).as_i64())
    } else {
        None
    }
}

pub fn dict_u32(dict: &QPdfDictionary, key: &str) -> Option<u32> {
    dict_i64(dict, key).and_then(|v| u32::try_from(v).ok())
}

pub fn describe_colorspace(dict: &QPdfDictionary) -> String {
    let Some(cs) = dict.get("/ColorSpace") else {
        return "unknown".to_string();
    };
    match cs.get_type() {
        QPdfObjectType::Name => cs.as_name(),
        QPdfObjectType::Array => {
            let arr = QPdfArray::from(cs);
            let head = arr
                .get(0)
                .filter(|o| o.get_type() == QPdfObjectType::Name)
                .map(|o| o.as_name())
                .unwrap_or_else(|| "array".to_string());
            if head == "/ICCBased"
                && let Some(prof) = arr.get(1)
                && prof.get_type() == QPdfObjectType::Stream
            {
                let pdict = qpdf::QPdfStream::from(prof).get_dictionary();
                if let Some(n) = dict_i64(&pdict, "/N") {
                    return format!("/ICCBased({n})");
                }
            }
            head
        }
        _ => "other".to_string(),
    }
}

pub fn describe_filter(dict: &QPdfDictionary) -> String {
    let Some(f) = dict.get("/Filter") else {
        return "raw".to_string();
    };
    match f.get_type() {
        QPdfObjectType::Name => f.as_name(),
        QPdfObjectType::Array => {
            let arr = QPdfArray::from(f);
            let names: Vec<String> = arr
                .iter()
                .filter(|o| o.get_type() == QPdfObjectType::Name)
                .map(|o| o.as_name())
                .collect();
            if names.len() == 1 {
                names[0].clone()
            } else {
                format!("[{}]", names.join(","))
            }
        }
        _ => "other".to_string(),
    }
}

pub fn is_compressible_image(dict: &QPdfDictionary, bpc: i64, cs: &str, filter: &str) -> bool {
    if bpc != 8 {
        return false;
    }
    if dict.has("/ImageMask") || dict.has("/Decode") {
        return false;
    }
    if let Some(mask) = dict.get("/Mask")
        && mask.get_type() == QPdfObjectType::Array
    {
        return false;
    }
    let ch = channels_from_cs(cs);
    matches!(
        (filter, ch),
        ("/DCTDecode" | "/FlateDecode" | "raw", Some(1 | 3))
    )
}

pub fn channels_from_cs(cs: &str) -> Option<u8> {
    match cs {
        "/DeviceGray" | "/ICCBased(1)" => Some(1),
        "/DeviceRGB" | "/ICCBased(3)" => Some(3),
        "/DeviceCMYK" | "/ICCBased(4)" => Some(4),
        _ => None,
    }
}

