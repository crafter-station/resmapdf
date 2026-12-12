use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use qpdf::{
    QPdf, QPdfArray, QPdfDictionary, QPdfObject, QPdfObjectLike, QPdfObjectType, QPdfScalar,
    QPdfStream, StreamDecodeLevel,
};
use subsetter::{GlyphRemapper, subset};
use ttf_parser::Face;

use crate::img_decode::compress_zlib_max;
use crate::io_safe::sha256_bytes;
use crate::struct_opt::get_effective_resources;

#[derive(Default)]
pub struct FontOptStats {
    pub deduplicated_fonts: usize,
    pub subsetted_fonts: usize,
    pub bytes_saved: usize,
}

pub fn optimize_fonts(pdf: &QPdf) -> FontOptStats {
    let mut stats = FontOptStats::default();
    let Ok(pages) = pdf.get_pages() else {
        return stats;
    };

    stats.deduplicated_fonts = deduplicate_font_streams(&pages);
    let used_bytes_by_font = collect_used_font_bytes(&pages);
    if used_bytes_by_font.is_empty() {
        return stats;
    }

    let mut font_dicts: HashMap<u32, QPdfDictionary> = HashMap::new();
    let mut visited_forms = HashSet::new();
    for page in &pages {
        if let Some(res) = get_effective_resources(page) {
            collect_font_dicts(&res, &mut font_dicts, &mut visited_forms);
        }
    }

    // Group all font dicts sharing the same /FontFile2 object ID (handles Microsoft Word's Type0 + WinAnsi pairs!)
    let mut by_ff2: HashMap<u32, Vec<(u32, QPdfDictionary)>> = HashMap::new();
    for (fid, fd) in font_dicts {
        if let Some(ff_id) = font_file2_id(&fd) {
            by_ff2.entry(ff_id).or_default().push((fid, fd));
        }
    }

    for (_ff_id, group) in by_ff2 {
        if let Some(saved) = subset_font_file2_group(pdf, &group, &used_bytes_by_font) {
            stats.subsetted_fonts += 1;
            stats.bytes_saved += saved;
        }
    }

    stats
}

fn font_file2_id(fd: &QPdfDictionary) -> Option<u32> {
    let target = if fd
        .get("/Subtype")
        .is_some_and(|o| o.get_type() == QPdfObjectType::Name && o.as_name() == "/Type0")
    {
        let arr = fd.get("/DescendantFonts")?;
        if arr.get_type() != QPdfObjectType::Array {
            return None;
        }
        let first = QPdfArray::from(arr).get(0)?;
        if first.get_type() != QPdfObjectType::Dictionary {
            return None;
        }
        QPdfDictionary::from(first)
    } else {
        QPdfDictionary::from(fd.as_object().clone())
    };
    let desc = target.get("/FontDescriptor")?;
    if desc.get_type() != QPdfObjectType::Dictionary {
        return None;
    }
    let ff2 = QPdfDictionary::from(desc).get("/FontFile2")?;
    if ff2.get_type() == QPdfObjectType::Stream && ff2.get_id() != 0 {
        Some(ff2.get_id())
    } else {
        None
    }
}

fn get_font_file2_stream(fd: &QPdfDictionary) -> Option<QPdfStream> {
    let target = if fd
        .get("/Subtype")
        .is_some_and(|o| o.get_type() == QPdfObjectType::Name && o.as_name() == "/Type0")
    {
        let first = QPdfArray::from(fd.get("/DescendantFonts")?).get(0)?;
        QPdfDictionary::from(first)
    } else {
        QPdfDictionary::from(fd.as_object().clone())
    };
    let desc = QPdfDictionary::from(target.get("/FontDescriptor")?);
    let ff2 = desc.get("/FontFile2")?;
    if ff2.get_type() == QPdfObjectType::Stream {
        Some(QPdfStream::from(ff2))
    } else {
        None
    }
}

struct Type0Pending {
    cid_dict: QPdfDictionary,
    max_cid: usize,
    cid_to_old_gid: Vec<(u16, u16)>,
}

fn subset_font_file2_group(
    pdf: &QPdf,
    group: &[(u32, QPdfDictionary)],
    used_bytes_by_font: &HashMap<u32, Vec<Vec<u8>>>,
) -> Option<usize> {
    let ff2 = get_font_file2_stream(&group[0].1)?;
    let orig_raw_len = ff2.get_data(StreamDecodeLevel::None).ok()?.len();
    if orig_raw_len < 4_000 {
        return None;
    }
    let ttf_data = ff2.get_data(StreamDecodeLevel::Generalized).ok()?;
    let ttf_bytes: &[u8] = &ttf_data;
    let face = Face::parse(ttf_bytes, 0).ok()?;
    let total_glyphs = face.number_of_glyphs();

    let mut union_gids: BTreeSet<u16> = BTreeSet::new();
    union_gids.insert(0);
    let mut needs_cmap = false;
    let mut uni_to_old_gid: BTreeMap<u16, u16> = BTreeMap::new();
    let mut type0_updates: Vec<Type0Pending> = Vec::new();
    let mut any_used = false;

    for (fid, fd) in group {
        let subtype = fd
            .get("/Subtype")
            .filter(|o| o.get_type() == QPdfObjectType::Name)
            .map(|o| o.as_name());
        let Some(chunks) = used_bytes_by_font.get(fid) else {
            // If another referencing font wasn't seen in parsed content streams, abort conservatively
            // so we never strip glyphs used inside annotations or form appearances.
            return None;
        };
        any_used = true;

        match subtype.as_deref() {
            Some("/Type0") => {
                let enc = fd.get("/Encoding")?;
                if enc.get_type() != QPdfObjectType::Name || enc.as_name() != "/Identity-H" {
                    return None;
                }
                let descs = fd.get("/DescendantFonts")?;
                if descs.get_type() != QPdfObjectType::Array {
                    return None;
                }
                let cid_obj = QPdfArray::from(descs).get(0)?;
                if cid_obj.get_type() != QPdfObjectType::Dictionary {
                    return None;
                }
                let cid_dict = QPdfDictionary::from(cid_obj);
                if cid_dict
                    .get("/Subtype")
                    .is_none_or(|o| o.get_type() != QPdfObjectType::Name || o.as_name() != "/CIDFontType2")
                {
                    return None;
                }
                let existing_map: Option<Vec<u8>> = match cid_dict.get("/CIDToGIDMap") {
                    None => None,
                    Some(o) if o.get_type() == QPdfObjectType::Name && o.as_name() == "/Identity" => None,
                    Some(o) if o.get_type() == QPdfObjectType::Stream => QPdfStream::from(o)
                        .get_data(StreamDecodeLevel::Generalized)
                        .ok()
                        .map(|d| d.to_vec()),
                    _ => return None,
                };
                let mut used_cids: BTreeSet<u16> = BTreeSet::new();
                for ch in chunks {
                    if ch.len() % 2 != 0 {
                        return None;
                    }
                    for pair in ch.as_chunks::<2>().0 {
                        used_cids.insert(u16::from_be_bytes(*pair));
                    }
                }
                let mut cid_to_old_gid = Vec::with_capacity(used_cids.len());
                for &cid in &used_cids {
                    let old_gid = if let Some(ref map_bytes) = existing_map {
                        let off = (cid as usize) * 2;
                        if off + 1 < map_bytes.len() {
                            u16::from_be_bytes([map_bytes[off], map_bytes[off + 1]])
                        } else {
                            0
                        }
                    } else {
                        cid
                    };
                    if old_gid < total_glyphs {
                        union_gids.insert(old_gid);
                        cid_to_old_gid.push((cid, old_gid));
                    }
                }
                let max_cid = used_cids.iter().copied().max().unwrap_or(0) as usize;
                type0_updates.push(Type0Pending {
                    cid_dict,
                    max_cid,
                    cid_to_old_gid,
                });
            }
            Some("/TrueType") => {
                needs_cmap = true;
                let code_map = build_simple_encoding_map(fd)?;
                let mut used_codes: BTreeSet<u8> = BTreeSet::new();
                for ch in chunks {
                    for &b in ch {
                        used_codes.insert(b);
                    }
                }
                for b in used_codes {
                    if let Some(ch) = code_map[b as usize] {
                        let cp = ch as u32;
                        if cp <= 0xFFFF
                            && let Some(gid) = face.glyph_index(ch)
                        {
                            union_gids.insert(gid.0);
                            uni_to_old_gid.insert(cp as u16, gid.0);
                        }
                    }
                }
            }
            _ => return None,
        }
    }

    if !any_used {
        return None;
    }

    let gids_vec: Vec<u16> = union_gids.into_iter().collect();
    let remapper = GlyphRemapper::new_from_glyphs_sorted(&gids_vec);
    let sub_base = subset(ttf_bytes, 0, &remapper).ok()?;

    let final_ttf = if needs_cmap {
        let mut uni_to_new: BTreeMap<u16, u16> = BTreeMap::new();
        for (uni, old_gid) in uni_to_old_gid {
            if let Some(new_gid) = remapper.get(old_gid) {
                uni_to_new.insert(uni, new_gid);
            }
        }
        let cmap_table = build_format4_cmap_table(&uni_to_new)?;
        inject_opentype_table(&sub_base, *b"cmap", &cmap_table)?
    } else {
        sub_base
    };

    let comp_ttf = compress_zlib_max(&final_ttf);
    let mut maps_comp: Vec<(QPdfDictionary, Vec<u8>)> = Vec::with_capacity(type0_updates.len());
    let mut total_map_bytes = 0usize;
    for upd in type0_updates {
        let mut new_map = vec![0u8; (upd.max_cid + 1) * 2];
        for (cid, old_gid) in upd.cid_to_old_gid {
            if let Some(new_gid) = remapper.get(old_gid) {
                let off = (cid as usize) * 2;
                let be = new_gid.to_be_bytes();
                new_map[off] = be[0];
                new_map[off + 1] = be[1];
            }
        }
        let cm = compress_zlib_max(&new_map);
        total_map_bytes += cm.len();
        maps_comp.push((upd.cid_dict, cm));
    }

    if comp_ttf.len() + total_map_bytes + 256 >= orig_raw_len {
        return None;
    }

    ff2.replace_data(comp_ttf.as_slice(), pdf.new_name("/FlateDecode"), pdf.new_null());
    ff2.get_dictionary()
        .set("/Length1", pdf.new_integer(final_ttf.len() as i64));

    for (cid_dict, comp_map) in maps_comp {
        let map_stream = pdf.new_stream(&comp_map);
        map_stream.replace_data(comp_map.as_slice(), pdf.new_name("/FlateDecode"), pdf.new_null());
        cid_dict.set("/CIDToGIDMap", map_stream.into_indirect());
    }

    Some(orig_raw_len.saturating_sub(comp_ttf.len() + total_map_bytes))
}

fn build_simple_encoding_map(fd: &QPdfDictionary) -> Option<[Option<char>; 256]> {
    let enc = fd.get("/Encoding")?;
    let mut table = [None; 256];
    let fill_winansi = |tbl: &mut [Option<char>; 256]| {
        for b in 0..=255u8 {
            tbl[b as usize] = winansi_to_char(b);
        }
    };
    match enc.get_type() {
        QPdfObjectType::Name => {
            if enc.as_name() != "/WinAnsiEncoding" {
                return None;
            }
            fill_winansi(&mut table);
            Some(table)
        }
        QPdfObjectType::Dictionary => {
            let ed = QPdfDictionary::from(enc);
            if let Some(base) = ed.get("/BaseEncoding")
                && (base.get_type() != QPdfObjectType::Name || base.as_name() != "/WinAnsiEncoding")
            {
                return None;
            }
            fill_winansi(&mut table);
            if let Some(diffs) = ed.get("/Differences")
                && diffs.get_type() == QPdfObjectType::Array
            {
                let mut cur_code: usize = 0;
                for item in QPdfArray::from(diffs).iter() {
                    match item.get_type() {
                        QPdfObjectType::Integer => {
                            cur_code = QPdfScalar::from(item).as_i64().max(0) as usize;
                        }
                        QPdfObjectType::Name => {
                            if cur_code < 256 {
                                let name = item.as_name();
                                let ch = agl_name_to_char(name.trim_start_matches('/'))?;
                                table[cur_code] = Some(ch);
                            }
                            cur_code += 1;
                        }
                        _ => {}
                    }
                }
            }
            Some(table)
        }
        _ => None,
    }
}

fn agl_name_to_char(name: &str) -> Option<char> {
    if name.len() == 1 {
        return name.chars().next();
    }
    if let Some(hex) = name.strip_prefix("uni")
        && hex.len() == 4
        && let Ok(v) = u32::from_str_radix(hex, 16)
    {
        return char::from_u32(v);
    }
    Some(match name {
        "space" => ' ',
        "exclam" => '!',
        "quotedbl" => '"',
        "numbersign" => '#',
        "dollar" => '$',
        "percent" => '%',
        "ampersand" => '&',
        "quotesingle" => '\'',
        "parenleft" => '(',
        "parenright" => ')',
        "asterisk" => '*',
        "plus" => '+',
        "comma" => ',',
        "hyphen" => '-',
        "period" => '.',
        "slash" => '/',
        "zero" => '0',
        "one" => '1',
        "two" => '2',
        "three" => '3',
        "four" => '4',
        "five" => '5',
        "six" => '6',
        "seven" => '7',
        "eight" => '8',
        "nine" => '9',
        "colon" => ':',
        "semicolon" => ';',
        "less" => '<',
        "equal" => '=',
        "greater" => '>',
        "question" => '?',
        "at" => '@',
        "bracketleft" => '[',
        "backslash" => '\\',
        "bracketright" => ']',
        "underscore" => '_',
        "quoteleft" => '\u{2018}',
        "quoteright" => '\u{2019}',
        "quotedblleft" => '\u{201C}',
        "quotedblright" => '\u{201D}',
        "endash" => '\u{2013}',
        "emdash" => '\u{2014}',
        "bullet" => '\u{2022}',
        "ellipsis" => '\u{2026}',
        "fi" => '\u{FB01}',
        "fl" => '\u{FB02}',
        "minus" => '\u{2212}',
        "copyright" => '\u{00A9}',
        "registered" => '\u{00AE}',
        "trademark" => '\u{2122}',
        "degree" => '\u{00B0}',
        "section" => '\u{00A7}',
        "Euro" => '\u{20AC}',
        "ntilde" => 'ñ',
        "Ntilde" => 'Ñ',
        "aacute" => 'á',
        "eacute" => 'é',
        "iacute" => 'í',
        "oacute" => 'ó',
        "uacute" => 'ú',
        "alpha" => 'α',
        "beta" => 'β',
        "gamma" => 'γ',
        "delta" => 'δ',
        "epsilon" => 'ε',
        "mu" => 'μ',
        "pi" => 'π',
        "sigma" => 'σ',
        "omega" => 'ω',
        "Delta" => 'Δ',
        "Sigma" => 'Σ',
        "Omega" => 'Ω',
        "plusminus" => '±',
        "multiply" => '×',
        "divide" => '÷',
        "lessequal" => '≤',
        "greaterequal" => '≥',
        "notequal" => '≠',
        "approxequal" => '≈',
        "infinity" => '∞',
        "radical" => '√',
        "integral" => '∫',
        "partialdiff" => '∂',
        "summation" => '∑',
        "product" => '∏',
        "bar" => '|',
        "tilde" => '~',
        "grave" => '`',
        "asciicircum" => '^',
        "asciitilde" => '~',
        "braceleft" => '{',
        "braceright" => '}',
        "nonbreakingspace" => '\u{00A0}',
        _ => return None,
    })
}

fn build_format4_cmap_table(map: &BTreeMap<u16, u16>) -> Option<Vec<u8>> {
    let entries: Vec<(u16, u16)> = map.iter().map(|(&u, &g)| (u, g)).collect();
    if entries.is_empty() {
        return None;
    }
    let mut end_codes: Vec<u16> = Vec::with_capacity(entries.len() + 1);
    let mut start_codes: Vec<u16> = Vec::with_capacity(entries.len() + 1);
    let mut id_deltas: Vec<i16> = Vec::with_capacity(entries.len() + 1);
    let mut id_range_offsets: Vec<u16> = Vec::with_capacity(entries.len() + 1);

    let mut i = 0;
    while i < entries.len() {
        let (s_u, s_g) = entries[i];
        let mut e_u = s_u;
        let delta = s_g.wrapping_sub(s_u) as i16;
        while i + 1 < entries.len() {
            let (nu, ng) = entries[i + 1];
            if nu == e_u.saturating_add(1) && ng.wrapping_sub(nu) as i16 == delta {
                e_u = nu;
                i += 1;
            } else {
                break;
            }
        }
        start_codes.push(s_u);
        end_codes.push(e_u);
        id_deltas.push(delta);
        id_range_offsets.push(0);
        i += 1;
    }
    if end_codes.last() != Some(&0xFFFF) {
        start_codes.push(0xFFFF);
        end_codes.push(0xFFFF);
        id_deltas.push(1);
        id_range_offsets.push(0);
    }

    let seg_count = end_codes.len() as u16;
    let seg_count_x2 = seg_count * 2;
    let mut search_range = 2u16;
    let mut entry_selector = 0u16;
    while search_range * 2 <= seg_count_x2 {
        search_range *= 2;
        entry_selector += 1;
    }
    let range_shift = seg_count_x2 - search_range;
    let subtable_len = 16 + (seg_count as usize) * 8;
    if subtable_len > u16::MAX as usize {
        return None;
    }

    let mut out = Vec::with_capacity(12 + subtable_len);
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&3u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&12u32.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&(subtable_len as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&seg_count_x2.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    for v in end_codes {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&0u16.to_be_bytes());
    for v in start_codes {
        out.extend_from_slice(&v.to_be_bytes());
    }
    for v in id_deltas {
        out.extend_from_slice(&v.to_be_bytes());
    }
    for v in id_range_offsets {
        out.extend_from_slice(&v.to_be_bytes());
    }
    Some(out)
}

fn inject_opentype_table(ttf: &[u8], tag: [u8; 4], payload: &[u8]) -> Option<Vec<u8>> {
    if ttf.len() < 12 {
        return None;
    }
    let sfnt_ver = &ttf[0..4];
    let num_tables = u16::from_be_bytes([ttf[4], ttf[5]]) as usize;
    if ttf.len() < 12 + num_tables * 16 {
        return None;
    }
    let mut tables: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        let t: [u8; 4] = ttf[rec..rec + 4].try_into().ok()?;
        let off = u32::from_be_bytes(ttf[rec + 8..rec + 12].try_into().ok()?) as usize;
        let len = u32::from_be_bytes(ttf[rec + 12..rec + 16].try_into().ok()?) as usize;
        if off + len > ttf.len() {
            return None;
        }
        let mut data = ttf[off..off + len].to_vec();
        if &t == b"head" && data.len() >= 12 {
            data[8..12].copy_from_slice(&0u32.to_be_bytes());
        }
        tables.insert(t, data);
    }
    tables.insert(tag, payload.to_vec());

    let n = tables.len() as u16;
    let mut search_range = 16u16;
    let mut entry_selector = 0u16;
    while (search_range / 16) * 2 <= n {
        search_range *= 2;
        entry_selector += 1;
    }
    let range_shift = n * 16 - search_range;

    let header_len = 12 + (n as usize) * 16;
    let mut out = Vec::with_capacity(ttf.len() + payload.len() + 64);
    out.extend_from_slice(sfnt_ver);
    out.extend_from_slice(&n.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let mut cur_off = header_len;
    let mut head_offset = None;
    for (t, data) in &tables {
        if t == b"head" {
            head_offset = Some(cur_off);
        }
        let csum = sfnt_checksum(data);
        out.extend_from_slice(t);
        out.extend_from_slice(&csum.to_be_bytes());
        out.extend_from_slice(&(cur_off as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        cur_off += (data.len() + 3) & !3;
    }
    for data in tables.values() {
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    if let Some(hoff) = head_offset
        && hoff + 12 <= out.len()
    {
        let whole = sfnt_checksum(&out);
        let adj = 0xB1B0_AFBAu32.wrapping_sub(whole);
        out[hoff + 8..hoff + 12].copy_from_slice(&adj.to_be_bytes());
    }
    Some(out)
}

fn sfnt_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };
        let b3 = if i + 3 < data.len() { data[i + 3] } else { 0 };
        sum = sum.wrapping_add(u32::from_be_bytes([b0, b1, b2, b3]));
        i += 4;
    }
    sum
}

fn deduplicate_font_streams(pages: &[QPdfDictionary]) -> usize {
    let mut seen_hashes: HashMap<String, QPdfObject> = HashMap::new();
    let mut visited_forms = HashSet::new();
    let mut count = 0usize;
    for page in pages {
        if let Some(res) = get_effective_resources(page) {
            dedup_fonts_in_res(&res, &mut seen_hashes, &mut visited_forms, &mut count);
        }
    }
    count
}

fn dedup_fonts_in_res(
    res: &QPdfDictionary,
    seen: &mut HashMap<String, QPdfObject>,
    visited_forms: &mut HashSet<u32>,
    count: &mut usize,
) {
    if let Some(fonts) = res.get("/Font")
        && fonts.get_type() == QPdfObjectType::Dictionary
    {
        let fdict = QPdfDictionary::from(fonts);
        for k in fdict.keys() {
            if let Some(fobj) = fdict.get(&k)
                && fobj.get_type() == QPdfObjectType::Dictionary
            {
                dedup_single_font(&QPdfDictionary::from(fobj), seen, count);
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
                let id = xst.get_id();
                if id != 0
                    && visited_forms.insert(id)
                    && let Some(sub) = xst.get_dictionary().get("/Resources")
                    && sub.get_type() == QPdfObjectType::Dictionary
                {
                    dedup_fonts_in_res(&QPdfDictionary::from(sub), seen, visited_forms, count);
                }
            }
        }
    }
}

fn dedup_single_font(
    fd: &QPdfDictionary,
    seen: &mut HashMap<String, QPdfObject>,
    count: &mut usize,
) {
    if let Some(desc) = fd.get("/FontDescriptor")
        && desc.get_type() == QPdfObjectType::Dictionary
    {
        let dd = QPdfDictionary::from(desc);
        for key in ["/FontFile", "/FontFile2", "/FontFile3"] {
            if let Some(ff) = dd.get(key)
                && ff.get_type() == QPdfObjectType::Stream
                && ff.get_id() != 0
                && let Ok(raw) = QPdfStream::from(ff.clone()).get_data(StreamDecodeLevel::None)
            {
                let sig = format!("{key}:{}", sha256_bytes(&raw));
                if let Some(canon) = seen.get(&sig) {
                    if canon.get_id() != ff.get_id() {
                        dd.set(key, canon.clone());
                        *count += 1;
                    }
                } else {
                    seen.insert(sig, ff);
                }
            }
        }
    }
    if let Some(descs) = fd.get("/DescendantFonts")
        && descs.get_type() == QPdfObjectType::Array
    {
        for item in QPdfArray::from(descs).iter() {
            if item.get_type() == QPdfObjectType::Dictionary {
                dedup_single_font(&QPdfDictionary::from(item), seen, count);
            }
        }
    }
}

fn collect_font_dicts(
    res: &QPdfDictionary,
    out: &mut HashMap<u32, QPdfDictionary>,
    visited_forms: &mut HashSet<u32>,
) {
    if let Some(fonts) = res.get("/Font")
        && fonts.get_type() == QPdfObjectType::Dictionary
    {
        let fdict = QPdfDictionary::from(fonts);
        for k in fdict.keys() {
            if let Some(fobj) = fdict.get(&k)
                && fobj.get_type() == QPdfObjectType::Dictionary
                && fobj.get_id() != 0
            {
                out.entry(fobj.get_id())
                    .or_insert_with(|| QPdfDictionary::from(fobj));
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
                let id = xst.get_id();
                if id != 0
                    && visited_forms.insert(id)
                    && let Some(sub) = xst.get_dictionary().get("/Resources")
                    && sub.get_type() == QPdfObjectType::Dictionary
                {
                    collect_font_dicts(&QPdfDictionary::from(sub), out, visited_forms);
                }
            }
        }
    }
}

fn collect_used_font_bytes(pages: &[QPdfDictionary]) -> HashMap<u32, Vec<Vec<u8>>> {
    let mut out: HashMap<u32, Vec<Vec<u8>>> = HashMap::new();
    let mut visited_forms = HashSet::new();
    for page in pages {
        let Some(res) = get_effective_resources(page) else {
            continue;
        };
        if let Ok(content) = page.get_page_content_data() {
            parse_text_usage(&content, &res, &mut out, &mut visited_forms, 0);
        }
    }
    out
}

fn parse_text_usage(
    data: &[u8],
    res: &QPdfDictionary,
    out: &mut HashMap<u32, Vec<Vec<u8>>>,
    visited_forms: &mut HashSet<u32>,
    depth: usize,
) {
    if depth > 6 {
        return;
    }
    let mut font_map: HashMap<String, u32> = HashMap::new();
    if let Some(fonts) = res.get("/Font")
        && fonts.get_type() == QPdfObjectType::Dictionary
    {
        let fd = QPdfDictionary::from(fonts);
        for k in fd.keys() {
            if let Some(fobj) = fd.get(&k)
                && fobj.get_id() != 0
            {
                font_map.insert(k, fobj.get_id());
            }
        }
    }
    let xdict = res
        .get("/XObject")
        .filter(|o| o.get_type() == QPdfObjectType::Dictionary)
        .map(QPdfDictionary::from);

    let mut cur_font: Option<u32> = None;
    let mut last_name: Option<String> = None;
    let mut pending_strings: Vec<Vec<u8>> = Vec::new();
    let mut i = 0usize;
    let n = data.len();

    while i < n {
        let b = data[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'%' {
            while i < n && data[i] != b'\n' && data[i] != b'\r' {
                i += 1;
            }
            continue;
        }
        if b == b'(' {
            let (s, next_i) = parse_pdf_literal_string(data, i);
            pending_strings.push(s);
            i = next_i;
            continue;
        }
        if b == b'<' {
            if i + 1 < n && data[i + 1] == b'<' {
                i += 2;
                continue;
            }
            let (s, next_i) = parse_pdf_hex_string(data, i);
            pending_strings.push(s);
            i = next_i;
            continue;
        }
        if b == b'[' || b == b']' || b == b'>' {
            i += 1;
            continue;
        }
        if b == b'/' {
            let start = i;
            i += 1;
            while i < n && !is_pdf_delim(data[i]) {
                i += 1;
            }
            last_name = Some(String::from_utf8_lossy(&data[start..i]).into_owned());
            continue;
        }
        let start = i;
        while i < n && !is_pdf_delim(data[i]) {
            i += 1;
        }
        if i == start {
            i += 1;
            continue;
        }
        let tok = &data[start..i];
        match tok {
            b"Tf" => {
                if let Some(ref name) = last_name {
                    cur_font = font_map.get(name).copied();
                }
                pending_strings.clear();
            }
            b"Tj" | b"TJ" | b"'" | b"\"" => {
                if let Some(fid) = cur_font {
                    let entry = out.entry(fid).or_default();
                    entry.append(&mut pending_strings);
                } else {
                    pending_strings.clear();
                }
            }
            b"Do" => {
                if let Some(ref name) = last_name
                    && let Some(ref xd) = xdict
                    && let Some(xo) = xd.get(name)
                    && xo.get_type() == QPdfObjectType::Stream
                {
                    let xst = QPdfStream::from(xo);
                    let id = xst.get_id();
                    if id != 0
                        && visited_forms.insert(id)
                        && xst.get_dictionary().get("/Subtype").is_some_and(|s| {
                            s.get_type() == QPdfObjectType::Name && s.as_name() == "/Form"
                        })
                        && let Ok(sub_bytes) = xst.get_data(StreamDecodeLevel::Generalized)
                    {
                        let sub_res = xst
                            .get_dictionary()
                            .get("/Resources")
                            .filter(|o| o.get_type() == QPdfObjectType::Dictionary)
                            .map(QPdfDictionary::from)
                            .unwrap_or_else(|| QPdfDictionary::from(res.as_object().clone()));
                        parse_text_usage(&sub_bytes, &sub_res, out, visited_forms, depth + 1);
                    }
                }
                pending_strings.clear();
            }
            _ => {
                if !tok
                    .iter()
                    .all(|c| c.is_ascii_digit() || *c == b'-' || *c == b'+' || *c == b'.')
                {
                    pending_strings.clear();
                }
            }
        }
    }
}

fn is_pdf_delim(b: u8) -> bool {
    b.is_ascii_whitespace()
        || matches!(
            b,
            b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
        )
}

fn parse_pdf_literal_string(data: &[u8], start: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = start + 1;
    let mut depth = 1usize;
    let n = data.len();
    while i < n && depth > 0 {
        let b = data[i];
        if b == b'\\' && i + 1 < n {
            i += 1;
            match data[i] {
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                b'b' => out.push(0x08),
                b'f' => out.push(0x0C),
                b'(' => out.push(b'('),
                b')' => out.push(b')'),
                b'\\' => out.push(b'\\'),
                b'\r' => {
                    if i + 1 < n && data[i + 1] == b'\n' {
                        i += 1;
                    }
                }
                b'\n' => {}
                c @ b'0'..=b'7' => {
                    let mut val = (c - b'0') as u32;
                    for _ in 0..2 {
                        if i + 1 < n && (b'0'..=b'7').contains(&data[i + 1]) {
                            i += 1;
                            val = val * 8 + (data[i] - b'0') as u32;
                        } else {
                            break;
                        }
                    }
                    out.push((val & 0xFF) as u8);
                }
                other => out.push(other),
            }
            i += 1;
        } else if b == b'(' {
            depth += 1;
            out.push(b);
            i += 1;
        } else if b == b')' {
            depth -= 1;
            if depth > 0 {
                out.push(b);
            }
            i += 1;
        } else {
            out.push(b);
            i += 1;
        }
    }
    (out, i)
}

fn parse_pdf_hex_string(data: &[u8], start: usize) -> (Vec<u8>, usize) {
    let mut nibbles = Vec::new();
    let mut i = start + 1;
    let n = data.len();
    while i < n && data[i] != b'>' {
        let b = data[i];
        if let Some(v) = match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        } {
            nibbles.push(v);
        }
        i += 1;
    }
    if i < n && data[i] == b'>' {
        i += 1;
    }
    if nibbles.len() % 2 == 1 {
        nibbles.push(0);
    }
    let out: Vec<u8> = nibbles
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| (p[0] << 4) | p[1])
        .collect();
    (out, i)
}

fn winansi_to_char(b: u8) -> Option<char> {
    if !(0x80..0xA0).contains(&b) {
        return char::from_u32(b as u32);
    }
    const CP1252_80_9F: [u16; 32] = [
        0x20AC, 0x0000, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x0000, 0x017D, 0x0000, 0x0000, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
        0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x0000, 0x017E, 0x0178,
    ];
    let cp = CP1252_80_9F[(b - 0x80) as usize];
    if cp == 0 {
        None
    } else {
        char::from_u32(cp as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_literal_and_hex_string_parsing() {
        let (s, idx) = parse_pdf_literal_string(b"(Hello \\(World\\)\\041) Tj", 0);
        assert_eq!(s, b"Hello (World)!");
        assert_eq!(idx, 21);

        let (h, hidx) = parse_pdf_hex_string(b"<0041 0042> Tj", 0);
        assert_eq!(h, vec![0x00, 0x41, 0x00, 0x42]);
        assert_eq!(hidx, 11);
    }

    #[test]
    fn test_format4_cmap_and_winansi() {
        assert_eq!(winansi_to_char(0x80), Some('€'));
        assert_eq!(winansi_to_char(0x41), Some('A'));
        let mut map = BTreeMap::new();
        map.insert(0x0041, 1);
        map.insert(0x0042, 2);
        map.insert(0x20AC, 3);
        let tbl = build_format4_cmap_table(&map).unwrap();
        assert_eq!(&tbl[0..4], &[0, 0, 0, 1]);
        assert!(tbl.len() > 24);
    }
}
