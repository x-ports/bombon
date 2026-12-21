use super::decode::read_usize;
use super::tokens::Cursor;
use crate::image::{Image, Rgba};

pub fn decode_ascii(cur: &mut Cursor<'_>) -> Result<Image, String> {
    let w = read_usize(cur, "ancho")?;
    let h = read_usize(cur, "alto")?;
    if w == 0 || h == 0 {
        return Err("dimensiones PBM invalidas".into());
    }
    let total = w * h;
    let mut bits = Vec::with_capacity(total);
    while bits.len() < total {
        let tok = cur.token()?;
        for b in tok.bytes() {
            match b {
                b'0' => bits.push(0u8),
                b'1' => bits.push(1u8),
                _ => return Err("PBM ASCII invalido (solo 0/1)".into()),
            }
        }
    }
    let mut img = Image::new(w, h);
    for (i, bit) in bits.into_iter().enumerate().take(total) {
        let c = if bit == 1 { Rgba::BLACK } else { Rgba::WHITE };
        img.set(i % w, i / w, c);
    }
    Ok(img)
}

pub fn decode_binary(cur: &mut Cursor<'_>) -> Result<Image, String> {
    let w = read_usize(cur, "ancho")?;
    let h = read_usize(cur, "alto")?;
    if w == 0 || h == 0 {
        return Err("dimensiones PBM invalidas".into());
    }
    cur.binary_start();
    let row_bytes = w.div_ceil(8);
    let mut img = Image::new(w, h);
    for y in 0..h {
        let row = cur.take(row_bytes)?;
        for x in 0..w {
            let bit = (row[x / 8] >> (7 - (x % 8))) & 1;
            let c = if bit == 1 { Rgba::BLACK } else { Rgba::WHITE };
            img.set(x, y, c);
        }
    }
    Ok(img)
}
