use crate::image::Image;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Bilinear,
    Area,
}

impl Filter {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.to_lowercase().as_str() {
            "nearest" | "point" => Ok(Self::Nearest),
            "bilinear" | "linear" => Ok(Self::Bilinear),
            "area" | "box" => Ok(Self::Area),
            other => Err(format!(
                "filtro desconocido: {other} (usa area, bilinear o nearest)"
            )),
        }
    }
}

pub fn resize(img: &Image, w: usize, h: usize, filter: Filter) -> Image {
    let w = w.max(1);
    let h = h.max(1);
    if img.is_empty() {
        return Image::new(w, h);
    }
    if img.width == w && img.height == h {
        return img.clone();
    }
    match filter {
        Filter::Nearest => super::resample::nearest(img, w, h),
        Filter::Bilinear => super::resample::bilinear(img, w, h),
        Filter::Area => super::area::area(img, w, h),
    }
}

pub fn fit_size(iw: usize, ih: usize, w: Option<usize>, h: Option<usize>) -> (usize, usize) {
    match (w, h) {
        (Some(w), Some(h)) => (w.max(1), h.max(1)),
        (Some(w), None) => {
            let w = w.max(1);
            let h = ((w as f64 * ih as f64 / iw as f64).round() as usize).max(1);
            (w, h)
        }
        (None, Some(h)) => {
            let h = h.max(1);
            let w = ((h as f64 * iw as f64 / ih as f64).round() as usize).max(1);
            (w, h)
        }
        (None, None) => (iw, ih),
    }
}
