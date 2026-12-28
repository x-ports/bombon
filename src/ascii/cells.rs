use super::grid::Cell;
use super::ink::{idx, ink_idx, shade_cell};
use super::mode::Mode;
use super::options::Options;
use super::subpix::{braille, half, quad};
use crate::image::Image;

pub struct Ctx<'a> {
    pub o: &'a Options,
    pub ramp: &'a [char],
    pub cov: &'a [f64],
    pub thr: f64,
    pub step: f64,
}

pub fn make_cell(m: &Mode, img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    match m.kind {
        "half" => half(img, x, y, c),
        "quad" => quad(img, x, y, c),
        "braille" => braille(img, x, y, c),
        _ => {
            let p = img.get(x, y);
            let i = if c.cov.is_empty() {
                idx(p.luminance(), x, y, c)
            } else {
                ink_idx(p.luminance(), x, y, c)
            };
            if !c.cov.is_empty() && c.o.color {
                shade_cell(c.ramp[i], p, c.cov[i])
            } else {
                Cell::new(c.ramp[i], p)
            }
        }
    }
}
