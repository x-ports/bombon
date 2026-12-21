use super::paint::{Painter, blend};
use crate::image::Rgba;

const BRAILLE_BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

pub fn braille(p: &mut Painter, bits: u8, fg: Rgba, x0: usize, y0: usize, x1: usize, y1: usize) {
    let cw = x1 - x0;
    let ch = y1 - y0;
    for dy in 0..4 {
        for dx in 0..2 {
            if bits & BRAILLE_BITS[dy][dx] == 0 {
                continue;
            }
            let ax = x0 + dx * cw / 2;
            let bx = x0 + (dx + 1) * cw / 2;
            let ay = y0 + dy * ch / 4;
            let by = y0 + (dy + 1) * ch / 4;
            let cx = (ax + bx) as f64 / 2.0;
            let cy = (ay + by) as f64 / 2.0;
            let r = (bx - ax).min(by - ay) as f64 * 0.42;
            let r2 = r * r;
            for py in ay..by {
                for px in ax..bx {
                    let ddx = px as f64 + 0.5 - cx;
                    let ddy = py as f64 + 0.5 - cy;
                    if ddx * ddx + ddy * ddy <= r2 {
                        blend(&mut p.img, px, py, fg, 255);
                    }
                }
            }
        }
    }
}
