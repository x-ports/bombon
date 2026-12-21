use super::info::PngInfo;
use super::sample::{channels, rgb_transparent, sample, to8, trns_u16};
use crate::image::Rgba;

pub fn decode_rows(data: &[u8], w: usize, h: usize, info: &PngInfo) -> Result<Vec<Rgba>, String> {
    let ch = channels(info.color_type)?;
    let depth = info.bit_depth;
    let row_bytes = (w * ch * depth as usize).div_ceil(8);
    if data.len() < h * row_bytes {
        return Err("filas PNG truncadas".into());
    }
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let row = &data[y * row_bytes..(y + 1) * row_bytes];
        for x in 0..w {
            let base = x * ch;
            let c = match info.color_type {
                0 => {
                    let s = sample(row, base, depth);
                    let g = to8(s, depth);
                    let a = if trns_u16(&info.trns, 0) == Some(s) { 0 } else { 255 };
                    Rgba::new(g, g, g, a)
                }
                2 => {
                    let (r, g, b) = (
                        sample(row, base, depth),
                        sample(row, base + 1, depth),
                        sample(row, base + 2, depth),
                    );
                    let a = if rgb_transparent(info, r, g, b) { 0 } else { 255 };
                    Rgba::new(to8(r, depth), to8(g, depth), to8(b, depth), a)
                }
                3 => {
                    let idx = sample(row, base, depth) as usize;
                    let p = info.palette.get(idx).ok_or("indice de paleta PNG fuera de rango")?;
                    Rgba::new(p[0], p[1], p[2], info.trns.get(idx).copied().unwrap_or(255))
                }
                4 => {
                    let g = to8(sample(row, base, depth), depth);
                    let a = to8(sample(row, base + 1, depth), depth);
                    Rgba::new(g, g, g, a)
                }
                _ => Rgba::new(
                    to8(sample(row, base, depth), depth),
                    to8(sample(row, base + 1, depth), depth),
                    to8(sample(row, base + 2, depth), depth),
                    to8(sample(row, base + 3, depth), depth),
                ),
            };
            out.push(c);
        }
    }
    Ok(out)
}
