use super::plane::Plane;
use super::state::{Component, Frame};
use crate::image::{Image, Rgba};

fn sample(plane: &Plane, comp: &Component, frame: &Frame, x: usize, y: usize) -> f64 {
    if plane.w == 0 || plane.h == 0 {
        return 0.0;
    }
    let fx = ((x as f64 + 0.5) * comp.h as f64 / frame.max_h as f64 - 0.5)
        .clamp(0.0, (plane.w - 1) as f64);
    let fy = ((y as f64 + 0.5) * comp.v as f64 / frame.max_v as f64 - 0.5)
        .clamp(0.0, (plane.h - 1) as f64);
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(plane.w - 1);
    let y1 = (y0 + 1).min(plane.h - 1);
    let tx = fx - x0 as f64;
    let ty = fy - y0 as f64;
    let top = plane.get(x0, y0) as f64 * (1.0 - tx) + plane.get(x1, y0) as f64 * tx;
    let bot = plane.get(x0, y1) as f64 * (1.0 - tx) + plane.get(x1, y1) as f64 * tx;
    top * (1.0 - ty) + bot * ty
}

fn clamp_f(v: f64) -> u8 {
    (v.round()).clamp(0.0, 255.0) as u8
}

pub fn compose(frame: &Frame, planes: &[Plane]) -> Result<Image, String> {
    if planes.len() < frame.comps.len() {
        return Err("planos JPEG incompletos".into());
    }
    let mut img = Image::new(frame.width, frame.height);
    if frame.comps.len() == 1 {
        let comp = &frame.comps[0];
        for y in 0..frame.height {
            for x in 0..frame.width {
                let v = clamp_f(sample(&planes[0], comp, frame, x, y));
                img.set(x, y, Rgba::rgb(v, v, v));
            }
        }
        return Ok(img);
    }
    if frame.comps.len() != 3 {
        return Err("JPEG con componentes no soportados".into());
    }
    for y in 0..frame.height {
        for x in 0..frame.width {
            let yy = sample(&planes[0], &frame.comps[0], frame, x, y);
            let cb = sample(&planes[1], &frame.comps[1], frame, x, y) - 128.0;
            let cr = sample(&planes[2], &frame.comps[2], frame, x, y) - 128.0;
            let r = yy + 1.402 * cr;
            let g = yy - 0.344_136 * cb - 0.714_136 * cr;
            let b = yy + 1.772 * cb;
            img.set(x, y, Rgba::rgb(clamp_f(r), clamp_f(g), clamp_f(b)));
        }
    }
    Ok(img)
}
