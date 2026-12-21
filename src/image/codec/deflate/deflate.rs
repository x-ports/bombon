use super::bits::BitWriter;
use super::matcher::Matcher;
use super::tables::{distance_code, fixed_lit_code, length_code};
use crate::image::codec::checksum::adler32;

fn emit_lit(bw: &mut BitWriter, sym: u16) {
    let (code, len) = fixed_lit_code(sym);
    bw.write_huff(code, len);
}

pub fn deflate_zlib(data: &[u8]) -> Vec<u8> {
    let mut bw = BitWriter::new();
    bw.write_bits(1, 1);
    bw.write_bits(1, 2);
    let mut m = Matcher::new(data);
    let mut pos = 0usize;
    while pos < data.len() {
        let (len, dist) = m.find(pos);
        if len >= 3 && dist > 0 {
            let (sym, extra_bits, extra_val) = length_code(len);
            emit_lit(&mut bw, sym);
            if extra_bits > 0 {
                bw.write_bits(extra_val as u32, extra_bits);
            }
            let (dsym, dextra, dval) = distance_code(dist);
            bw.write_huff(dsym as u32, 5);
            if dextra > 0 {
                bw.write_bits(dval as u32, dextra);
            }
            for j in 1..len {
                m.insert(pos + j);
            }
            pos += len;
        } else {
            emit_lit(&mut bw, data[pos] as u16);
            pos += 1;
        }
    }
    emit_lit(&mut bw, 256);
    let body = bw.finish();
    let mut out = Vec::with_capacity(body.len() + 6);
    out.extend_from_slice(&[0x78, 0x01]);
    out.extend_from_slice(&body);
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}
