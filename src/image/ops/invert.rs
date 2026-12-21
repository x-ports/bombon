use crate::image::Image;

pub fn invert(img: &mut Image) {
    img.map_pixels(|p| p.invert());
}
