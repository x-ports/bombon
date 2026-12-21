fn paeth(a: i32, b: i32, c: i32) -> i32 {
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

pub fn unfilter(
    raw: &[u8],
    width: usize,
    height: usize,
    bits_per_pixel: usize,
) -> Result<Vec<u8>, String> {
    let row_bytes = (width * bits_per_pixel).div_ceil(8);
    let bpp = bits_per_pixel.div_ceil(8).max(1);
    let need = height
        .checked_mul(row_bytes + 1)
        .ok_or("PNG demasiado grande")?;
    if raw.len() < need {
        return Err("datos de imagen PNG truncados".into());
    }
    let mut out = vec![0u8; row_bytes * height];
    for y in 0..height {
        let src = &raw[y * (row_bytes + 1)..y * (row_bytes + 1) + row_bytes + 1];
        let ft = src[0];
        let line = &src[1..];
        let base = y * row_bytes;
        for x in 0..row_bytes {
            let left = if x >= bpp { out[base + x - bpp] } else { 0 };
            let up = if y > 0 { out[base - row_bytes + x] } else { 0 };
            let upleft = if y > 0 && x >= bpp {
                out[base - row_bytes + x - bpp]
            } else {
                0
            };
            let pred = match ft {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left as i32, up as i32, upleft as i32) as u8,
                _ => return Err(format!("filtro PNG desconocido: {ft}")),
            };
            out[base + x] = line[x].wrapping_add(pred);
        }
    }
    Ok(out)
}
