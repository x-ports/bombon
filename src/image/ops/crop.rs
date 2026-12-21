use crate::image::Image;

pub fn crop(img: &Image, x: usize, y: usize, w: usize, h: usize) -> Result<Image, String> {
    if w == 0 || h == 0 {
        return Err("crop requiere ancho y alto positivos".into());
    }
    let x1 = x.checked_add(w).ok_or("crop fuera de rango")?;
    let y1 = y.checked_add(h).ok_or("crop fuera de rango")?;
    if x1 > img.width || y1 > img.height {
        return Err(format!(
            "crop fuera de limites: imagen {}x{}, region x={} y={} {}x{}",
            img.width, img.height, x, y, w, h
        ));
    }
    let mut out = Image::new(w, h);
    for dy in 0..h {
        for dx in 0..w {
            out.set(dx, dy, img.get(x + dx, y + dy));
        }
    }
    Ok(out)
}
