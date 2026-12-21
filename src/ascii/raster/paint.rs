use super::glyphs::{Atlas, Glyph, atlas};
use crate::image::{Image, Rgba};
use std::collections::HashMap;

pub struct Painter {
    pub img: Image,
    cache: HashMap<(u32, usize, usize), Vec<u8>>,
}

impl Painter {
    pub fn new(w: usize, h: usize, bg: Rgba) -> Self {
        Self { img: Image::filled(w, h, bg), cache: HashMap::new() }
    }

    pub fn fill_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, c: Rgba) {
        let x1 = x1.min(self.img.width);
        let y1 = y1.min(self.img.height);
        let c = Rgba::rgb(c.r, c.g, c.b);
        for y in y0.min(self.img.height)..y1 {
            for x in x0.min(self.img.width)..x1 {
                self.img.set(x, y, c);
            }
        }
    }
}

pub fn blend(img: &mut Image, x: usize, y: usize, fg: Rgba, a: u8) {
    if a == 0 || x >= img.width || y >= img.height {
        return;
    }
    if a == 255 {
        img.set(x, y, Rgba::rgb(fg.r, fg.g, fg.b));
        return;
    }
    let p = img.get(x, y);
    let af = a as u32;
    let inv = 255 - af;
    let mix = |f: u8, d: u8| ((f as u32 * af + d as u32 * inv + 127) / 255) as u8;
    img.set(x, y, Rgba::new(mix(fg.r, p.r), mix(fg.g, p.g), mix(fg.b, p.b), 255));
}

fn scale_alpha(a: &Atlas, g: &Glyph, dw: usize, dh: usize) -> Vec<u8> {
    if dw == g.w && dh == g.h {
        return a.data[g.offset..g.offset + g.w * g.h].to_vec();
    }
    let mut out = vec![0u8; dw * dh];
    let fw = g.w as f64;
    let fh = g.h as f64;
    for y in 0..dh {
        let fy = ((y as f64 + 0.5) * fh / dh as f64 - 0.5).clamp(0.0, fh - 1.0);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(g.h - 1);
        let ty = fy - y0 as f64;
        for x in 0..dw {
            let fx = ((x as f64 + 0.5) * fw / dw as f64 - 0.5).clamp(0.0, fw - 1.0);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(g.w - 1);
            let tx = fx - x0 as f64;
            let a00 = a.alpha(g, x0, y0) as f64;
            let a10 = a.alpha(g, x1, y0) as f64;
            let a01 = a.alpha(g, x0, y1) as f64;
            let a11 = a.alpha(g, x1, y1) as f64;
            let top = a00 * (1.0 - tx) + a10 * tx;
            let bot = a01 * (1.0 - tx) + a11 * tx;
            out[y * dw + x] = (top * (1.0 - ty) + bot * ty).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

pub fn draw_glyph(p: &mut Painter, ch: char, fg: Rgba, x0: usize, y0: usize, x1: usize, y1: usize) {
    let dw = x1.saturating_sub(x0);
    let dh = y1.saturating_sub(y0);
    if dw == 0 || dh == 0 {
        return;
    }
    let key = (ch as u32, dw, dh);
    if !p.cache.contains_key(&key) {
        let a = atlas();
        let g = a.glyph(ch).or_else(|| a.glyph('?'));
        let data = match g {
            Some(g) => scale_alpha(a, &g, dw, dh),
            None => vec![0u8; dw * dh],
        };
        p.cache.insert(key, data);
    }
    let Some(alpha) = p.cache.get(&key) else { return };
    for yy in 0..dh {
        for xx in 0..dw {
            let a = alpha[yy * dw + xx];
            if a != 0 {
                blend(&mut p.img, x0 + xx, y0 + yy, fg, a);
            }
        }
    }
}
