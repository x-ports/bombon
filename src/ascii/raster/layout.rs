use super::size::Target;
use crate::image::{Image, Rgba};

pub struct Plan {
    pub rw: usize,
    pub rh: usize,
    pub fw: usize,
    pub fh: usize,
    pub ox: isize,
    pub oy: isize,
}

pub fn plan(lw: usize, lh: usize, target: Target, cover: bool) -> Result<Plan, String> {
    if lw == 0 || lh == 0 {
        return Err("nada que exportar".into());
    }
    match target {
        Target::Native => Ok(Plan { rw: lw, rh: lh, fw: lw, fh: lh, ox: 0, oy: 0 }),
        Target::Width(w) => {
            let h = ((w as f64 * lh as f64 / lw as f64).round() as usize).max(1);
            Ok(Plan { rw: w, rh: h, fw: w, fh: h, ox: 0, oy: 0 })
        }
        Target::Canvas(tw, th) => {
            let sx = tw as f64 / lw as f64;
            let sy = th as f64 / lh as f64;
            let s = if cover { sx.max(sy) } else { sx.min(sy) };
            let mut rw = ((lw as f64 * s).round() as usize).max(1);
            let mut rh = ((lh as f64 * s).round() as usize).max(1);
            if cover {
                rw = rw.max(tw);
                rh = rh.max(th);
                let ox = -(((rw - tw) / 2) as isize);
                let oy = -(((rh - th) / 2) as isize);
                Ok(Plan { rw, rh, fw: tw, fh: th, ox, oy })
            } else {
                rw = rw.min(tw);
                rh = rh.min(th);
                let ox = ((tw - rw) / 2) as isize;
                let oy = ((th - rh) / 2) as isize;
                Ok(Plan { rw, rh, fw: tw, fh: th, ox, oy })
            }
        }
    }
}

pub fn compose(render: Image, plan: Plan, bg: Rgba) -> Image {
    if render.width == plan.fw && render.height == plan.fh && plan.ox == 0 && plan.oy == 0 {
        return render;
    }
    let mut out = Image::filled(plan.fw, plan.fh, bg);
    for y in 0..render.height {
        for x in 0..render.width {
            let dx = x as isize + plan.ox;
            let dy = y as isize + plan.oy;
            if dx >= 0 && dy >= 0 && (dx as usize) < plan.fw && (dy as usize) < plan.fh {
                out.set(dx as usize, dy as usize, render.get(x, y));
            }
        }
    }
    out
}
