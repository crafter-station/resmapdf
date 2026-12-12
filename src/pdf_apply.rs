use qpdf::{ObjectStreamMode, QPdf, QPdfObjectLike, QPdfObjectType, QPdfStream, StreamDataMode};

use crate::error::{ResmaError, ResmaResult};
use crate::mrc::MrcOutput;

pub enum EncodedPayload {
    KeepOriginal,
    Jpeg {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
        channels: u8,
    },
    FlateImage {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
        channels: u8,
        bpc: u8,
    },
    CcittG4 {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
    },
    Mrc(MrcOutput),
}

pub fn apply_payload_to_pdf(
    pdf: &QPdf,
    obj_id: u32,
    obj_gen: u32,
    payload: &EncodedPayload,
    mrc_pages: &mut usize,
) -> ResmaResult<()> {
    match payload {
        EncodedPayload::KeepOriginal => {}
        EncodedPayload::Jpeg {
            bytes,
            width,
            height,
            channels,
        } => {
            if let Some(obj) = pdf.get_object_by_id(obj_id, obj_gen)
                && obj.get_type() == QPdfObjectType::Stream
            {
                let stream = QPdfStream::from(obj);
                let dict = stream.get_dictionary();
                stream.replace_data(bytes.as_slice(), pdf.new_name("/DCTDecode"), pdf.new_null());
                dict.set("/Width", pdf.new_integer(*width as i64));
                dict.set("/Height", pdf.new_integer(*height as i64));
                dict.set("/BitsPerComponent", pdf.new_integer(8));
                dict.set(
                    "/ColorSpace",
                    pdf.new_name(if *channels == 1 {
                        "/DeviceGray"
                    } else {
                        "/DeviceRGB"
                    }),
                );
                dict.remove("/DecodeParms");
                dict.remove("/Decode");
            }
        }
        EncodedPayload::FlateImage {
            bytes,
            width,
            height,
            channels,
            bpc,
        } => {
            if let Some(obj) = pdf.get_object_by_id(obj_id, obj_gen)
                && obj.get_type() == QPdfObjectType::Stream
            {
                let stream = QPdfStream::from(obj);
                let dict = stream.get_dictionary();
                stream.replace_data(
                    bytes.as_slice(),
                    pdf.new_name("/FlateDecode"),
                    pdf.new_null(),
                );
                dict.set("/Width", pdf.new_integer(*width as i64));
                dict.set("/Height", pdf.new_integer(*height as i64));
                dict.set("/BitsPerComponent", pdf.new_integer(*bpc as i64));
                dict.set(
                    "/ColorSpace",
                    pdf.new_name(if *channels == 1 {
                        "/DeviceGray"
                    } else {
                        "/DeviceRGB"
                    }),
                );
                dict.remove("/DecodeParms");
                dict.remove("/Decode");
            }
        }
        EncodedPayload::CcittG4 {
            bytes,
            width,
            height,
        } => {
            if let Some(obj) = pdf.get_object_by_id(obj_id, obj_gen)
                && obj.get_type() == QPdfObjectType::Stream
            {
                let stream = QPdfStream::from(obj);
                let dict = stream.get_dictionary();
                let dp = pdf.new_dictionary();
                dp.set("/K", pdf.new_integer(-1));
                dp.set("/Columns", pdf.new_integer(*width as i64));
                dp.set("/Rows", pdf.new_integer(*height as i64));
                dp.set("/BlackIs1", pdf.new_bool(false));
                dp.set("/EndOfBlock", pdf.new_bool(true));
                stream.replace_data(bytes.as_slice(), pdf.new_name("/CCITTFaxDecode"), dp);
                dict.set("/Width", pdf.new_integer(*width as i64));
                dict.set("/Height", pdf.new_integer(*height as i64));
                dict.set("/BitsPerComponent", pdf.new_integer(1));
                dict.set("/ColorSpace", pdf.new_name("/DeviceGray"));
                dict.remove("/Decode");
            }
        }
        EncodedPayload::Mrc(mrc) => {
            let bg_stream = pdf.new_stream(&mrc.bg_jpeg);
            let bg_dict = bg_stream.get_dictionary();
            bg_dict.set("/Type", pdf.new_name("/XObject"));
            bg_dict.set("/Subtype", pdf.new_name("/Image"));
            bg_dict.set("/Width", pdf.new_integer(mrc.bg_w as i64));
            bg_dict.set("/Height", pdf.new_integer(mrc.bg_h as i64));
            bg_dict.set("/ColorSpace", pdf.new_name("/DeviceRGB"));
            bg_dict.set("/BitsPerComponent", pdf.new_integer(8));
            bg_stream.replace_data(
                mrc.bg_jpeg.as_slice(),
                pdf.new_name("/DCTDecode"),
                pdf.new_null(),
            );
            let bg_ref = bg_stream.into_indirect();

            let mask_stream = pdf.new_stream(&mrc.mask_data);
            let mask_dict = mask_stream.get_dictionary();
            mask_dict.set("/Type", pdf.new_name("/XObject"));
            mask_dict.set("/Subtype", pdf.new_name("/Image"));
            mask_dict.set("/ImageMask", pdf.new_bool(true));
            mask_dict.set("/Width", pdf.new_integer(mrc.mask_w as i64));
            mask_dict.set("/Height", pdf.new_integer(mrc.mask_h as i64));
            mask_dict.set("/BitsPerComponent", pdf.new_integer(1));
            let decode_arr = pdf.new_array();
            decode_arr.push(pdf.new_integer(0));
            decode_arr.push(pdf.new_integer(1));
            mask_dict.set("/Decode", decode_arr);
            if mrc.mask_is_ccitt {
                let dp = pdf.new_dictionary();
                dp.set("/K", pdf.new_integer(-1));
                dp.set("/Columns", pdf.new_integer(mrc.mask_w as i64));
                dp.set("/Rows", pdf.new_integer(mrc.mask_h as i64));
                dp.set("/BlackIs1", pdf.new_bool(false));
                dp.set("/EndOfBlock", pdf.new_bool(true));
                mask_stream.replace_data(
                    mrc.mask_data.as_slice(),
                    pdf.new_name("/CCITTFaxDecode"),
                    dp,
                );
            } else {
                mask_stream.replace_data(
                    mrc.mask_data.as_slice(),
                    pdf.new_name("/FlateDecode"),
                    pdf.new_null(),
                );
            }
            let mask_ref = mask_stream.into_indirect();

            let fg_stream = pdf.new_stream(&mrc.fg_jpeg);
            let fg_dict = fg_stream.get_dictionary();
            fg_dict.set("/Type", pdf.new_name("/XObject"));
            fg_dict.set("/Subtype", pdf.new_name("/Image"));
            fg_dict.set("/Width", pdf.new_integer(mrc.fg_w as i64));
            fg_dict.set("/Height", pdf.new_integer(mrc.fg_h as i64));
            fg_dict.set("/ColorSpace", pdf.new_name("/DeviceRGB"));
            fg_dict.set("/BitsPerComponent", pdf.new_integer(8));
            fg_dict.set("/Mask", mask_ref);
            fg_stream.replace_data(
                mrc.fg_jpeg.as_slice(),
                pdf.new_name("/DCTDecode"),
                pdf.new_null(),
            );
            let fg_ref = fg_stream.into_indirect();

            let xobjs = pdf.new_dictionary();
            xobjs.set("/Bg", bg_ref);
            xobjs.set("/Fg", fg_ref);
            let res = pdf.new_dictionary();
            res.set("/XObject", xobjs);
            let bbox = pdf.new_array();
            bbox.push(pdf.new_integer(0));
            bbox.push(pdf.new_integer(0));
            bbox.push(pdf.new_integer(1));
            bbox.push(pdf.new_integer(1));

            let form_content = b"q 1 0 0 1 0 0 cm /Bg Do Q\nq 1 0 0 1 0 0 cm /Fg Do Q\n";
            if let Some(obj) = pdf.get_object_by_id(obj_id, obj_gen)
                && obj.get_type() == QPdfObjectType::Stream
            {
                let existing = QPdfStream::from(obj);
                let fdict = existing.get_dictionary();
                for k in [
                    "/Width",
                    "/Height",
                    "/ColorSpace",
                    "/BitsPerComponent",
                    "/DecodeParms",
                    "/Decode",
                    "/ImageMask",
                    "/Mask",
                    "/SMask",
                    "/Interpolate",
                    "/Intent",
                ] {
                    fdict.remove(k);
                }
                fdict.set("/Type", pdf.new_name("/XObject"));
                fdict.set("/Subtype", pdf.new_name("/Form"));
                fdict.set("/FormType", pdf.new_integer(1));
                fdict.set("/BBox", bbox);
                fdict.set("/Resources", res);
                existing.replace_data(form_content, pdf.new_null(), pdf.new_null());
                *mrc_pages += 1;
            }
        }
    }
    Ok(())
}

pub fn write_qpdf_opt(pdf: &QPdf) -> ResmaResult<Vec<u8>> {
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
