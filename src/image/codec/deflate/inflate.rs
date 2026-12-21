use super::bits::BitReader;
use super::dynamic::read_dynamic;
use super::huffman::Huffman;
use super::inflate_block::{coded_block, stored_block};
use super::tables::{fixed_dist_lengths, fixed_lit_lengths};
use crate::image::codec::checksum::adler32;

pub fn inflate_zlib(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("flujo zlib truncado".into());
    }
    let cmf = data[0];
    let flg = data[1];
    if cmf & 0x0F != 8 || cmf >> 4 > 7 {
        return Err("cabecera zlib invalida".into());
    }
    if (((cmf as u16) << 8) | flg as u16) % 31 != 0 {
        return Err("checksum de cabecera zlib invalido".into());
    }
    if flg & 0x20 != 0 {
        return Err("zlib con diccionario no soportado".into());
    }
    let mut br = BitReader::new(&data[2..]);
    let out = inflate_blocks(&mut br)?;
    br.align_byte();
    let pos = br.byte_pos() + 2;
    let footer = data.get(pos..pos + 4).ok_or("falta adler32 en zlib")?;
    let expected = u32::from_be_bytes([footer[0], footer[1], footer[2], footer[3]]);
    if adler32(&out) != expected {
        return Err("adler32 invalido".into());
    }
    Ok(out)
}

fn inflate_blocks(br: &mut BitReader<'_>) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let bfinal = br.read_bit()?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => stored_block(br, &mut out)?,
            1 => {
                let lit = Huffman::from_lengths(&fixed_lit_lengths())?;
                let dist = Huffman::from_lengths(&fixed_dist_lengths())?;
                coded_block(br, &lit, &dist, &mut out)?;
            }
            2 => {
                let (lit, dist) = read_dynamic(br)?;
                coded_block(br, &lit, &dist, &mut out)?;
            }
            _ => return Err("tipo de bloque deflate invalido".into()),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(out)
}
