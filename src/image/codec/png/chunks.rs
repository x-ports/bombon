use super::info::{Ihdr, PngInfo, be_u32, parse_ihdr};
use crate::image::codec::checksum::crc32;

pub fn parse(data: &[u8]) -> Result<PngInfo, String> {
    const SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if data.len() < 8 || data[..8] != SIG {
        return Err("firma PNG invalida".into());
    }
    let mut pos = 8usize;
    let mut ihdr: Option<Ihdr> = None;
    let mut palette = Vec::new();
    let mut trns = Vec::new();
    let mut idat = Vec::new();
    let mut ended = false;
    while pos + 12 <= data.len() {
        let len = be_u32(data, pos) as usize;
        let cstart = pos + 4;
        let dstart = pos + 8;
        let dend = dstart.checked_add(len).ok_or("chunk PNG gigante")?;
        if dend + 4 > data.len() {
            return Err("chunk PNG truncado".into());
        }
        let kind = &data[cstart..cstart + 4];
        if crc32(&data[cstart..dend]) != be_u32(data, dend) {
            return Err("CRC de chunk PNG invalido".into());
        }
        let body = &data[dstart..dend];
        match kind {
            b"IHDR" => ihdr = Some(parse_ihdr(body)?),
            b"PLTE" => {
                if body.len() % 3 != 0 || body.len() > 768 {
                    return Err("PLTE invalido".into());
                }
                palette = body.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            }
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => {
                ended = true;
                break;
            }
            _ => {}
        }
        pos = dend + 4;
    }
    let ihdr = ihdr.ok_or("PNG sin IHDR")?;
    if !ended {
        return Err("PNG incompleto".into());
    }
    if ihdr.color_type == 3 && palette.is_empty() {
        return Err("PNG indexado sin paleta".into());
    }
    Ok(PngInfo {
        width: ihdr.width,
        height: ihdr.height,
        bit_depth: ihdr.bit_depth,
        color_type: ihdr.color_type,
        interlace: ihdr.interlace,
        palette,
        trns,
        idat,
    })
}
