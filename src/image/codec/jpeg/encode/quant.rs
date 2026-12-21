use super::super::zigzag::ZIGZAG;
use super::huffman_data::{CHR_QUANT, LUM_QUANT};

pub fn scale_table(base: &[u16; 64], quality: u8) -> [u16; 64] {
    let q = quality.clamp(1, 100) as u32;
    let scale = if q < 50 { 5000 / q } else { 200 - q * 2 };
    let mut out = [0u16; 64];
    for i in 0..64 {
        let v = (base[i] as u32 * scale + 50) / 100;
        out[i] = v.clamp(1, 255) as u16;
    }
    out
}

pub fn scale_tables(quality: u8) -> [[u16; 64]; 2] {
    [scale_table(&LUM_QUANT, quality), scale_table(&CHR_QUANT, quality)]
}

pub fn table_for(comp: usize) -> usize {
    if comp == 0 { 0 } else { 1 }
}

pub fn quantize(coef: &[f32; 64], quant: &[u16; 64]) -> [i32; 64] {
    let mut natural = [0i32; 64];
    for i in 0..64 {
        let v = (coef[i] / quant[i] as f32).round() as i32;
        natural[i] = v.clamp(-1023, 1023);
    }
    let mut zz = [0i32; 64];
    for k in 0..64 {
        zz[k] = natural[ZIGZAG[k]];
    }
    zz
}
