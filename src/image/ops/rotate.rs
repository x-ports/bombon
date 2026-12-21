use crate::image::Image;

pub fn rotate(img: &Image, degrees: i32) -> Result<Image, String> {
    let deg = ((degrees % 360) + 360) % 360;
    let (w, h) = (img.width, img.height);
    match deg {
        0 => Ok(img.clone()),
        90 => {
            let mut out = Image::new(h, w);
            for y in 0..w {
                for x in 0..h {
                    out.set(x, y, img.get(y, h - 1 - x));
                }
            }
            Ok(out)
        }
        180 => {
            let mut out = Image::new(w, h);
            for y in 0..h {
                for x in 0..w {
                    out.set(x, y, img.get(w - 1 - x, h - 1 - y));
                }
            }
            Ok(out)
        }
        270 => {
            let mut out = Image::new(h, w);
            for y in 0..w {
                for x in 0..h {
                    out.set(x, y, img.get(w - 1 - y, x));
                }
            }
            Ok(out)
        }
        _ => Err(format!("rotacion no soportada: {degrees} (usa 90, 180 o 270)")),
    }
}
