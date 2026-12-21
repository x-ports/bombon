use crate::image::Image;

pub fn grayscale(img: &mut Image) {
    img.map_pixels(|p| p.gray());
}
