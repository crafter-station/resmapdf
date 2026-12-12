use std::collections::{HashMap, HashSet};

use qpdf::{
    QPdf, QPdfArray, QPdfDictionary, QPdfObject, QPdfObjectLike, QPdfObjectType, QPdfStream,
    StreamDecodeLevel,
};

use crate::error::{ResmaError, ResmaResult};
use crate::img_decode::{compress_zlib_max, scalar_f64};
use crate::inspect::{describe_colorspace, describe_filter, dict_u32};
use crate::io_safe::sha256_bytes;

pub fn get_effective_resources(page_dict: &QPdfDictionary) -> Option<QPdfDictionary> {
    if let Some(res) = page_dict.get("/Resources")
        && res.get_type() == QPdfObjectType::Dictionary
    {
        return Some(QPdfDictionary::from(res));
    }
    let mut cur = page_dict.get("/Parent");
    for _ in 0..8 {
        let Some(p) = cur else { break };
        if p.get_type() != QPdfObjectType::Dictionary {
            break;
        }
        let pd = QPdfDictionary::from(p);
        if let Some(res) = pd.get("/Resources")
            && res.get_type() == QPdfObjectType::Dictionary
        {
            return Some(QPdfDictionary::from(res));
        }
        cur = pd.get("/Parent");
    }
    None
}

pub fn strip_doc_metadata(pdf: &QPdf) {
    if let Some(root) = pdf.get_root() {
        root.remove("/Metadata");
        root.remove("/PieceInfo");
    }
    if let Some(trailer) = pdf.get_trailer() {
        trailer.remove("/Info");
    }
}

pub fn strip_nested_bloat(pdf: &QPdf) {
    let Ok(pages) = pdf.get_pages() else {
        return;
    };
    let mut visited = HashSet::new();
    for page_dict in &pages {
        page_dict.remove("/Thumb");
        page_dict.remove("/Metadata");
        page_dict.remove("/PieceInfo");
        if let Some(res) = get_effective_resources(page_dict) {
            strip_resources_metadata(&res, &mut visited);
        }
    }
}

fn strip_resources_metadata(res: &QPdfDictionary, visited: &mut HashSet<u32>) {
    let Some(xobjs) = res.get("/XObject") else {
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
        let st = QPdfStream::from(val);
        let id = st.get_id();
        if id != 0 && !visited.insert(id) {
            continue;
        }
        let d = st.get_dictionary();
        d.remove("/Metadata");
        d.remove("/PieceInfo");
        if let Some(sub_res) = d.get("/Resources")
            && sub_res.get_type() == QPdfObjectType::Dictionary
        {
            strip_resources_metadata(&QPdfDictionary::from(sub_res), visited);
        }
    }
}

pub fn deduplicate_all_images_and_smasks(pdf: &QPdf) -> ResmaResult<usize> {
    let pages = pdf
        .get_pages()
        .map_err(|e| ResmaError::bad_input(format!("failed reading pages: {e}")))?;
    let mut hash_to_canonical: HashMap<String, QPdfObject> = HashMap::new();
    let mut visited_forms = HashSet::new();
    let mut dedup_count = 0usize;

    for page_dict in &pages {
        if let Some(res) = get_effective_resources(page_dict) {
            dedup_walk_resources(
                &res,
                &mut hash_to_canonical,
                &mut visited_forms,
                &mut dedup_count,
            );
        }
    }
    Ok(dedup_count)
}

fn dedup_walk_resources(
    res: &QPdfDictionary,
    hash_to_canonical: &mut HashMap<String, QPdfObject>,
    visited_forms: &mut HashSet<u32>,
    dedup_count: &mut usize,
) {
    let Some(xobjs) = res.get("/XObject") else {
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
        let st = QPdfStream::from(val.clone());
        let sdict = st.get_dictionary();
        let subtype = sdict
            .get("/Subtype")
            .filter(|o| o.get_type() == QPdfObjectType::Name)
            .map(|o| o.as_name());

        if subtype.as_deref() == Some("/Form") {
            let id = st.get_id();
            if id != 0
                && visited_forms.insert(id)
                && let Some(sub_res) = sdict.get("/Resources")
                && sub_res.get_type() == QPdfObjectType::Dictionary
            {
                dedup_walk_resources(
                    &QPdfDictionary::from(sub_res),
                    hash_to_canonical,
                    visited_forms,
                    dedup_count,
                );
            }
            continue;
        }
        if subtype.as_deref() != Some("/Image") {
            continue;
        }

        if let Some(sm) = sdict.get("/SMask")
            && sm.get_type() == QPdfObjectType::Stream
        {
            let sm_st = QPdfStream::from(sm.clone());
            let sm_d = sm_st.get_dictionary();
            if let Ok(raw) = sm_st.get_data(StreamDecodeLevel::None) {
                let sm_sig = format!(
                    "smask:{}:{}:{}:{}",
                    dict_u32(&sm_d, "/Width").unwrap_or(0),
                    dict_u32(&sm_d, "/Height").unwrap_or(0),
                    describe_filter(&sm_d),
                    sha256_bytes(&raw)
                );
                if let Some(canon) = hash_to_canonical.get(&sm_sig) {
                    if canon.get_id() != sm.get_id() && canon.get_id() != 0 {
                        sdict.set("/SMask", canon.clone());
                        *dedup_count += 1;
                    }
                } else if sm.get_id() != 0 {
                    hash_to_canonical.insert(sm_sig, sm);
                }
            }
        }

        let sm_id = sdict.get("/SMask").map(|o| o.get_id()).unwrap_or(0);
        if let Ok(raw) = st.get_data(StreamDecodeLevel::None) {
            let sig = format!(
                "img:{}:{}:{}:{}:{}:{}",
                dict_u32(&sdict, "/Width").unwrap_or(0),
                dict_u32(&sdict, "/Height").unwrap_or(0),
                describe_colorspace(&sdict),
                describe_filter(&sdict),
                sm_id,
                sha256_bytes(&raw)
            );
            if let Some(canon) = hash_to_canonical.get(&sig) {
                if canon.get_id() != val.get_id() && canon.get_id() != 0 {
                    xdict.set(&key, canon.clone());
                    *dedup_count += 1;
                }
            } else if val.get_id() != 0 {
                hash_to_canonical.insert(sig, val);
            }
        }
    }
}

pub fn recompress_all_non_image_flate_streams(pdf: &QPdf) -> usize {
    let Ok(pages) = pdf.get_pages() else {
        return 0;
    };
    let mut improved = 0usize;
    let mut seen = HashSet::new();

    let mut try_recomp = |st: &QPdfStream| {
        let id = st.get_id();
        if id != 0 && !seen.insert(id) {
            return;
        }
        let d = st.get_dictionary();
        if d.has("/DecodeParms") {
            return;
        }
        let filt = describe_filter(&d);
        if filt != "/FlateDecode" && filt != "raw" {
            return;
        }
        let Ok(raw) = st.get_data(StreamDecodeLevel::None) else {
            return;
        };
        let Ok(uncomp) = st.get_data(StreamDecodeLevel::Generalized) else {
            return;
        };
        if uncomp.len() < 128 {
            return;
        }
        let best = compress_zlib_max(&uncomp);
        if best.len() + 16 < raw.len() {
            st.replace_data(best, pdf.new_name("/FlateDecode"), pdf.new_null());
            improved += 1;
        }
    };

    for page_dict in &pages {
        if let Some(contents) = page_dict.get("/Contents") {
            match contents.get_type() {
                QPdfObjectType::Stream => try_recomp(&QPdfStream::from(contents)),
                QPdfObjectType::Array => {
                    for item in QPdfArray::from(contents).iter() {
                        if item.get_type() == QPdfObjectType::Stream {
                            try_recomp(&QPdfStream::from(item));
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(res) = get_effective_resources(page_dict) {
            if let Some(fonts) = res.get("/Font")
                && fonts.get_type() == QPdfObjectType::Dictionary
            {
                let fdict = QPdfDictionary::from(fonts);
                for k in fdict.keys() {
                    if let Some(fobj) = fdict.get(&k)
                        && fobj.get_type() == QPdfObjectType::Dictionary
                    {
                        recompress_font_streams(&QPdfDictionary::from(fobj), &mut try_recomp);
                    }
                }
            }
            if let Some(xobjs) = res.get("/XObject")
                && xobjs.get_type() == QPdfObjectType::Dictionary
            {
                let xdict = QPdfDictionary::from(xobjs);
                for k in xdict.keys() {
                    if let Some(xo) = xdict.get(&k)
                        && xo.get_type() == QPdfObjectType::Stream
                    {
                        let xst = QPdfStream::from(xo);
                        let xd = xst.get_dictionary();
                        if xd.get("/Subtype").is_some_and(|s| {
                            s.get_type() == QPdfObjectType::Name && s.as_name() == "/Form"
                        }) {
                            try_recomp(&xst);
                        }
                    }
                }
            }
        }
    }
    improved
}

fn recompress_font_streams<F: FnMut(&QPdfStream)>(font_dict: &QPdfDictionary, try_recomp: &mut F) {
    if let Some(tu) = font_dict.get("/ToUnicode")
        && tu.get_type() == QPdfObjectType::Stream
    {
        try_recomp(&QPdfStream::from(tu));
    }
    if let Some(desc) = font_dict.get("/FontDescriptor")
        && desc.get_type() == QPdfObjectType::Dictionary
    {
        let dd = QPdfDictionary::from(desc);
        for key in ["/FontFile", "/FontFile2", "/FontFile3"] {
            if let Some(ff) = dd.get(key)
                && ff.get_type() == QPdfObjectType::Stream
            {
                try_recomp(&QPdfStream::from(ff));
            }
        }
    }
    if let Some(descs) = font_dict.get("/DescendantFonts")
        && descs.get_type() == QPdfObjectType::Array
    {
        for item in QPdfArray::from(descs).iter() {
            if item.get_type() == QPdfObjectType::Dictionary {
                recompress_font_streams(&QPdfDictionary::from(item), try_recomp);
            }
        }
    }
}

pub fn resolve_image_rendered_inches(pdf: &QPdf) -> HashMap<u32, (f64, f64)> {
    let mut out: HashMap<u32, (f64, f64)> = HashMap::new();
    let Ok(pages) = pdf.get_pages() else {
        return out;
    };
    for page_dict in &pages {
        let Some(res) = get_effective_resources(page_dict) else {
            continue;
        };
        let Ok(content) = page_dict.get_page_content_data() else {
            continue;
        };
        walk_ctm_stream(&content, &res, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut out, 0);
    }
    out
}

fn walk_ctm_stream(
    content: &[u8],
    res: &QPdfDictionary,
    base_ctm: [f64; 6],
    out: &mut HashMap<u32, (f64, f64)>,
    depth: usize,
) {
    if depth > 4 {
        return;
    }
    let Some(xobjs) = res.get("/XObject") else {
        return;
    };
    if xobjs.get_type() != QPdfObjectType::Dictionary {
        return;
    }
    let xdict = QPdfDictionary::from(xobjs);
    let text = String::from_utf8_lossy(content);
    let mut stack: Vec<[f64; 6]> = vec![base_ctm];
    let mut nums: Vec<f64> = Vec::new();
    let mut last_name: Option<String> = None;

    for tok in text.split_whitespace() {
        if tok == "q" {
            let top = *stack.last().unwrap_or(&base_ctm);
            stack.push(top);
            nums.clear();
        } else if tok == "Q" {
            if stack.len() > 1 {
                stack.pop();
            }
            nums.clear();
        } else if tok == "cm" {
            if nums.len() >= 6 {
                let n = nums.len();
                let t = [
                    nums[n - 6],
                    nums[n - 5],
                    nums[n - 4],
                    nums[n - 3],
                    nums[n - 2],
                    nums[n - 1],
                ];
                if let Some(cur) = stack.last_mut() {
                    *cur = mul_ctm(t, *cur);
                }
            }
            nums.clear();
        } else if tok == "Do" {
            if let Some(ref name) = last_name
                && let Some(xo) = xdict.get(name)
                && xo.get_type() == QPdfObjectType::Stream
            {
                let xst = QPdfStream::from(xo);
                let xd = xst.get_dictionary();
                let subtype = xd
                    .get("/Subtype")
                    .filter(|o| o.get_type() == QPdfObjectType::Name)
                    .map(|o| o.as_name());
                let m = *stack.last().unwrap_or(&base_ctm);
                if subtype.as_deref() == Some("/Image") {
                    let obj_id = xst.get_id();
                    let w_in = m[0].hypot(m[1]) / 72.0;
                    let h_in = m[2].hypot(m[3]) / 72.0;
                    if obj_id != 0 && w_in > 0.05 && h_in > 0.05 {
                        out.entry(obj_id)
                            .and_modify(|e| {
                                e.0 = e.0.max(w_in);
                                e.1 = e.1.max(h_in);
                            })
                            .or_insert((w_in, h_in));
                    }
                } else if subtype.as_deref() == Some("/Form")
                    && let Ok(sub_bytes) = xst.get_data(StreamDecodeLevel::Generalized)
                {
                    let sub_res = xd
                        .get("/Resources")
                        .filter(|o| o.get_type() == QPdfObjectType::Dictionary)
                        .map(QPdfDictionary::from)
                        .unwrap_or_else(|| QPdfDictionary::from(res.as_object().clone()));
                    let mut form_ctm = m;
                    if let Some(mat) = xd.get("/Matrix")
                        && mat.get_type() == QPdfObjectType::Array
                    {
                        let ma = QPdfArray::from(mat);
                        if ma.len() == 6 {
                            let fm = [
                                scalar_f64(&ma.get(0).unwrap()),
                                scalar_f64(&ma.get(1).unwrap()),
                                scalar_f64(&ma.get(2).unwrap()),
                                scalar_f64(&ma.get(3).unwrap()),
                                scalar_f64(&ma.get(4).unwrap()),
                                scalar_f64(&ma.get(5).unwrap()),
                            ];
                            form_ctm = mul_ctm(fm, m);
                        }
                    }
                    walk_ctm_stream(&sub_bytes, &sub_res, form_ctm, out, depth + 1);
                }
            }
            nums.clear();
            last_name = None;
        } else if tok.starts_with('/') {
            last_name = Some(tok.to_string());
        } else if let Ok(v) = tok.parse::<f64>() {
            nums.push(v);
            if nums.len() > 12 {
                nums.drain(0..(nums.len() - 6));
            }
        } else {
            nums.clear();
        }
    }
}

fn mul_ctm(t: [f64; 6], m: [f64; 6]) -> [f64; 6] {
    [
        t[0] * m[0] + t[1] * m[2],
        t[0] * m[1] + t[1] * m[3],
        t[2] * m[0] + t[3] * m[2],
        t[2] * m[1] + t[3] * m[3],
        t[4] * m[0] + t[5] * m[2] + m[4],
        t[4] * m[1] + t[5] * m[3] + m[5],
    ]
}
