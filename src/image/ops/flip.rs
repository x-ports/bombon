use crate::image::Image;

pub fn flip(img: &Image, horizontal: bool, vertical: bool) -> Image {
    let mut out = Image::new(img.width, img.height);
    for y in 0..img.height {
        for x in 0..img.width {
            let sx = if horizontal { img.width - 1 - x } else { x };
            let sy = if vertical { img.height - 1 - y } else { y };
            out.set(x, y, img.get(sx, sy));
        }
    }
    out
}
