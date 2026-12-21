use super::bits::BitReader;
use super::huffman::Huffman;
use super::tables::{DIST_BASE, DIST_EXTRA, LEN_BASE, LEN_EXTRA};

pub fn stored_block(br: &mut BitReader<'_>, out: &mut Vec<u8>) -> Result<(), String> {
    br.align_byte();
    let hdr = br.take_aligned(4)?;
    let len = u16::from_le_bytes([hdr[0], hdr[1]]);
    let nlen = u16::from_le_bytes([hdr[2], hdr[3]]);
    if len != !nlen {
        return Err("bloque almacenado deflate invalido".into());
    }
    let data = br.take_aligned(len as usize)?;
    out.extend_from_slice(data);
    Ok(())
}

pub fn coded_block(
    br: &mut BitReader<'_>,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    loop {
        let sym = lit.decode(br)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            257..=285 => {
                let idx = (sym - 257) as usize;
                let len = LEN_BASE[idx] as usize + br.read_bits(LEN_EXTRA[idx])? as usize;
                let dsym = dist.decode(br)? as usize;
                if dsym >= DIST_BASE.len() {
                    return Err("codigo de distancia invalido".into());
                }
                let distance =
                    DIST_BASE[dsym] as usize + br.read_bits(DIST_EXTRA[dsym])? as usize;
                if distance == 0 || distance > out.len() {
                    return Err("distancia deflate fuera de ventana".into());
                }
                for _ in 0..len {
                    let b = out[out.len() - distance];
                    out.push(b);
                }
            }
            _ => return Err("simbolo de longitud invalido".into()),
        }
    }
}
