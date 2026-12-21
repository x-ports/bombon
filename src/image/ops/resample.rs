use crate::image::{Image, Rgba, round_u8};

pub fn nearest(img: &Image, w: usize, h: usize) -> Image {
    let mut out = Image::new(w, h);
    for y in 0..h {
        let sy = (y * img.height) / h;
        for x in 0..w {
            let sx = (x * img.width) / w;
            out.set(x, y, img.get(sx.min(img.width - 1), sy.min(img.height - 1)));
        }
    }
    out
}

fn mix(a: Rgba, b: Rgba, c: Rgba, d: Rgba, fx: f64, fy: f64) -> Rgba {
    let lerp = |p: f64, q: f64, t: f64| p + (q - p) * t;
    let ch = |p: u8, q: u8, r: u8, s: u8| {
        let top = lerp(p as f64, q as f64, fx);
        let bot = lerp(r as f64, s as f64, fx);
        round_u8(lerp(top, bot, fy))
    };
    Rgba::new(
        ch(a.r, b.r, c.r, d.r),
        ch(a.g, b.g, c.g, d.g),
        ch(a.b, b.b, c.b, d.b),
        ch(a.a, b.a, c.a, d.a),
    )
}

pub fn bilinear(img: &Image, w: usize, h: usize) -> Image {
    let mut out = Image::new(w, h);
    let iw = img.width as f64;
    let ih = img.height as f64;
    for y in 0..h {
        let fy = (((y as f64 + 0.5) * ih / h as f64) - 0.5).clamp(0.0, ih - 1.0);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(img.height - 1);
        let ty = fy - y0 as f64;
        for x in 0..w {
            let fx = (((x as f64 + 0.5) * iw / w as f64) - 0.5).clamp(0.0, iw - 1.0);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(img.width - 1);
            let tx = fx - x0 as f64;
            let p = mix(
                img.get(x0, y0),
                img.get(x1, y0),
                img.get(x0, y1),
                img.get(x1, y1),
                tx,
                ty,
            );
            out.set(x, y, p);
        }
    }
    out
}
