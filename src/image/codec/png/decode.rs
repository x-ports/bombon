use super::interlace::decode_interlaced;
use super::pixels::decode_rows;
use super::sample::channels;
use super::unfilter::unfilter;
use crate::image::Image;
use crate::image::codec::deflate::inflate_zlib;

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let info = super::chunks::parse(data)?;
    let raw = inflate_zlib(&info.idat)?;
    let pixels = if info.interlace == 0 {
        let ch = channels(info.color_type)?;
        let bpp = ch * info.bit_depth as usize;
        let filtered = unfilter(&raw, info.width, info.height, bpp)?;
        decode_rows(&filtered, info.width, info.height, &info)?
    } else {
        decode_interlaced(&raw, &info)?
    };
    Ok(Image::from_pixels(info.width, info.height, pixels))
}
