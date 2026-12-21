use crate::image::{Image, Rgba};

fn premul16(p: Rgba) -> (u64, u64, u64, u64) {
    let a = p.a as u64;
    let a16 = a * 257;
    if a == 0 {
        return (0, 0, 0, 0);
    }
    let ch = |v: u8| (v as u64 * 257 * a) / 255;
    (ch(p.r), ch(p.g), ch(p.b), a16)
}

pub fn area(img: &Image, w: usize, h: usize) -> Image {
    let sw = img.width;
    let sh = img.height;
    let mut out = Image::new(w, h);
    for y in 0..h {
        let y0 = y * sh / h;
        let mut y1 = (y + 1) * sh / h;
        if y1 <= y0 {
            y1 = (y0 + 1).min(sh);
        }
        for x in 0..w {
            let x0 = x * sw / w;
            let mut x1 = (x + 1) * sw / w;
            if x1 <= x0 {
                x1 = (x0 + 1).min(sw);
            }
            let (mut sr, mut sg, mut sb, mut sa, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let (r, g, b, a) = premul16(img.get(xx, yy));
                    sr += r;
                    sg += g;
                    sb += b;
                    sa += a;
                    n += 1;
                }
            }
            if n == 0 {
                continue;
            }
            let (ar, ag, ab, aa) = (sr / n, sg / n, sb / n, sa / n);
            let mut c = Rgba::new(0, 0, 0, (aa >> 8) as u8);
            if aa > 0 {
                c.r = ((ar * 0xffff / aa) >> 8) as u8;
                c.g = ((ag * 0xffff / aa) >> 8) as u8;
                c.b = ((ab * 0xffff / aa) >> 8) as u8;
            }
            out.set(x, y, c);
        }
    }
    out
}
