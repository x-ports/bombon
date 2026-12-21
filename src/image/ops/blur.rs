use crate::image::{Image, Rgba};

fn pass(img: &Image, horizontal: bool, radius: usize) -> Image {
    let (w, h) = (img.width, img.height);
    let mut out = Image::new(w, h);
    let r = radius as isize;
    for y in 0..h {
        for x in 0..w {
            let (mut sr, mut sg, mut sb, mut sa, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for d in -r..=r {
                let (sx, sy) = if horizontal {
                    ((x as isize + d).clamp(0, w as isize - 1) as usize, y)
                } else {
                    (x, (y as isize + d).clamp(0, h as isize - 1) as usize)
                };
                let p = img.get(sx, sy);
                sr += p.r as u64;
                sg += p.g as u64;
                sb += p.b as u64;
                sa += p.a as u64;
                n += 1;
            }
            out.set(
                x,
                y,
                Rgba::new((sr / n) as u8, (sg / n) as u8, (sb / n) as u8, (sa / n) as u8),
            );
        }
    }
    out
}

pub fn blur(img: &Image, radius: usize) -> Result<Image, String> {
    if radius == 0 {
        return Ok(img.clone());
    }
    if radius > 128 {
        return Err("radius de blur demasiado grande (max 128)".into());
    }
    if img.is_empty() {
        return Ok(img.clone());
    }
    Ok(pass(&pass(img, true, radius), false, radius))
}
