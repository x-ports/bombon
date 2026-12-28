use super::cells::{Ctx, make_cell};
use super::grid::Grid;
use super::mode::{ASCII_RAMP, Mode, mode_by_name};
use super::options::Options;
use super::raster::coverage;
use crate::image::Image;
use crate::image::ops::levels::apply_levels;
use crate::image::ops::resize::{Filter, resize};

fn has_range(img: &Image) -> bool {
    let (mut lo, mut hi) = (255.0f64, 0.0f64);
    for p in &img.pixels {
        let l = p.luminance();
        lo = lo.min(l);
        hi = hi.max(l);
    }
    hi - lo >= 16.0
}

fn ramp_cov(m: Mode, ramp: &[char]) -> Vec<f64> {
    if m.kind != "ramp" || m.cell_aspect < 0.9 {
        return Vec::new();
    }
    let cov: Vec<f64> = ramp.iter().map(|&ch| coverage(ch).unwrap_or(0.0)).collect();
    if cov.iter().all(|&c| c <= 0.0) { Vec::new() } else { cov }
}

pub fn convert(img: &Image, opts: &Options) -> Grid {
    let mut o = opts.clone();
    o.width = o.effective_width();
    if img.is_empty() || o.width < 1 {
        return Grid::new(0, 0);
    }
    let m = mode_by_name(&o.mode);
    let ratio = img.height as f64 / img.width as f64;
    let w = o.width;
    let mut h = o.height;
    if h < 1 {
        h = ((w as f64 * ratio * m.aspect()).round() as usize).max(1);
    }
    let mut small = resize(img, w * m.cols, h * m.rows, Filter::Area);
    let cjk = m.kind == "ramp" && m.cell_aspect >= 0.9;
    let auto = o.contrast || ((m.kind == "braille" || cjk) && has_range(&small));
    let adj = auto
        || (o.gamma > 0.0 && o.gamma != 1.0)
        || (o.brightness > 0.0 && o.brightness != 1.0)
        || (o.saturation > 0.0 && o.saturation != 1.0);
    if adj {
        apply_levels(&mut small, auto, o.gamma, o.clip, o.brightness, o.saturation);
    }
    let mut ramp: Vec<char> = if !o.ramp.is_empty() {
        o.ramp.chars().collect()
    } else {
        m.ramp.chars().collect()
    };
    if m.kind == "ramp" && ramp.len() < 2 {
        ramp = ASCII_RAMP.chars().collect();
    }
    let cov = ramp_cov(m, &ramp);
    let thr = if o.threshold <= 0 || o.threshold > 255 {
        128.0
    } else {
        o.threshold as f64
    };
    let step = 255.0 / (ramp.len().max(2) - 1) as f64;
    let ctx = Ctx { o: &o, ramp: &ramp, cov: &cov, thr, step };
    let mut grid = Grid::new(w, h);
    for y in 0..h {
        for x in 0..w {
            grid.set(x, y, make_cell(&m, &small, x, y, &ctx));
        }
    }
    grid
}
