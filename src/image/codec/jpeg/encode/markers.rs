use super::super::zigzag::ZIGZAG;
use super::huffman_data::{
    AC_CHR_BITS, AC_CHR_VALS, AC_LUM_BITS, AC_LUM_VALS, DC_CHR_BITS, DC_CHR_VALS, DC_LUM_BITS,
    DC_LUM_VALS,
};

fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.push(0xFF);
    out.push(marker);
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(body);
}

fn write_dqt(out: &mut Vec<u8>, id: u8, table: &[u16; 64]) {
    let mut body = Vec::with_capacity(65);
    body.push(id);
    for k in 0..64 {
        body.push(table[ZIGZAG[k]] as u8);
    }
    segment(out, 0xDB, &body);
}

fn write_dht(out: &mut Vec<u8>, class: u8, id: u8, bits: &[u8; 16], vals: &[u8]) {
    let mut body = Vec::with_capacity(1 + 16 + vals.len());
    body.push((class << 4) | id);
    body.extend_from_slice(bits);
    body.extend_from_slice(vals);
    segment(out, 0xC4, &body);
}

pub fn headers(width: usize, height: usize, quant: &[[u16; 64]; 2]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0xFF, 0xD8]);
    let app0: [u8; 14] = [
        b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0,
    ];
    segment(&mut out, 0xE0, &app0);
    write_dqt(&mut out, 0, &quant[0]);
    write_dqt(&mut out, 1, &quant[1]);
    let mut sof = Vec::with_capacity(15);
    sof.push(8);
    sof.extend_from_slice(&(height as u16).to_be_bytes());
    sof.extend_from_slice(&(width as u16).to_be_bytes());
    sof.push(3);
    sof.extend_from_slice(&[1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    segment(&mut out, 0xC0, &sof);
    write_dht(&mut out, 0, 0, &DC_LUM_BITS, &DC_LUM_VALS);
    write_dht(&mut out, 1, 0, &AC_LUM_BITS, &AC_LUM_VALS);
    write_dht(&mut out, 0, 1, &DC_CHR_BITS, &DC_CHR_VALS);
    write_dht(&mut out, 1, 1, &AC_CHR_BITS, &AC_CHR_VALS);
    let sos: [u8; 10] = [3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0];
    segment(&mut out, 0xDA, &sos);
    out
}
