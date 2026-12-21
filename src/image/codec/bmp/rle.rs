use super::header::Header;
use crate::image::{Image, Rgba};

fn put(h: &Header, img: &mut Image, row: usize, x: usize, idx: usize) {
    if row >= h.height || x >= h.width {
        return;
    }
    let p = h.palette.get(idx).copied().unwrap_or([0, 0, 0]);
    let y = if h.top_down { row } else { h.height - 1 - row };
    img.set(x, y, Rgba::rgb(p[0], p[1], p[2]));
}

pub fn decode_rle(h: &Header, data: &[u8]) -> Result<Image, String> {
    let is4 = h.bpp == 4;
    let mut img = Image::new(h.width, h.height);
    let mut pos = h.data_offset;
    let mut x = 0usize;
    let mut row = 0usize;
    loop {
        if pos + 2 > data.len() {
            return Err("BMP RLE truncado".into());
        }
        let count = data[pos] as usize;
        let val = data[pos + 1];
        pos += 2;
        if count > 0 {
            for i in 0..count {
                let idx = if is4 {
                    if i % 2 == 0 { (val >> 4) as usize } else { (val & 0x0F) as usize }
                } else {
                    val as usize
                };
                put(h, &mut img, row, x, idx);
                x += 1;
            }
            continue;
        }
        match val {
            0 => {
                x = 0;
                row += 1;
                if row >= h.height {
                    break;
                }
            }
            1 => break,
            2 => {
                if pos + 2 > data.len() {
                    return Err("BMP RLE delta truncado".into());
                }
                x += data[pos] as usize;
                row += data[pos + 1] as usize;
                pos += 2;
                if row >= h.height {
                    break;
                }
            }
            n => {
                let n = n as usize;
                let bytes = if is4 { n.div_ceil(2) } else { n };
                let padded = bytes + (bytes & 1);
                if pos + padded > data.len() {
                    return Err("BMP RLE absoluto truncado".into());
                }
                for i in 0..n {
                    let idx = if is4 {
                        let b = data[pos + i / 2];
                        if i % 2 == 0 { (b >> 4) as usize } else { (b & 0x0F) as usize }
                    } else {
                        data[pos + i] as usize
                    };
                    put(h, &mut img, row, x, idx);
                    x += 1;
                }
                pos += padded;
            }
        }
    }
    Ok(img)
}
