use super::frame::{decode_frame, table_size};
use super::reader::Reader;
use crate::image::Image;

fn parse_gce(r: &mut Reader<'_>, transparent: &mut Option<u8>) -> Result<(), String> {
    let n = r.u8()? as usize;
    if n >= 4 {
        let gce = r.take(n)?;
        *transparent = if gce[0] & 1 != 0 { Some(gce[3]) } else { None };
    } else {
        r.take(n)?;
    }
    r.skip_subblocks()
}

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let mut r = Reader::new(data);
    let header = r.take(6)?;
    if header != b"GIF87a" && header != b"GIF89a" {
        return Err("firma GIF invalida".into());
    }
    let sw = r.u16le()? as usize;
    let sh = r.u16le()? as usize;
    if sw == 0 || sh == 0 {
        return Err("dimensiones GIF invalidas".into());
    }
    let packed = r.u8()?;
    let _bg = r.u8()?;
    let _aspect = r.u8()?;
    let gct = if packed & 0x80 != 0 {
        Some(r.color_table(table_size(packed))?)
    } else {
        None
    };
    let mut transparent: Option<u8> = None;
    loop {
        match r.u8()? {
            0x3B => return Err("GIF sin fotograma".into()),
            0x21 => {
                let label = r.u8()?;
                if label == 0xF9 {
                    parse_gce(&mut r, &mut transparent)?;
                } else {
                    r.skip_subblocks()?;
                }
            }
            0x2C => return decode_frame(&mut r, sw, sh, gct.as_deref(), transparent),
            other => return Err(format!("bloque GIF desconocido: 0x{other:02x}")),
        }
    }
}
