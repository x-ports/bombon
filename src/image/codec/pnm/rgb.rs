use super::decode::{next_value, read_header, scale, VectorMode};
use super::tokens::Cursor;
use crate::image::{Image, Rgba};

pub fn decode(cur: &mut Cursor<'_>, mode: VectorMode) -> Result<Image, String> {
    let (w, h, maxval) = read_header(cur)?;
    if mode == VectorMode::Binary {
        cur.binary_start();
    }
    let mut img = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let r = scale(next_value(cur, mode, maxval)?, maxval);
            let g = scale(next_value(cur, mode, maxval)?, maxval);
            let b = scale(next_value(cur, mode, maxval)?, maxval);
            img.set(x, y, Rgba::rgb(r, g, b));
        }
    }
    Ok(img)
}
