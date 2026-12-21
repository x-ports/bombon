mod bits;
mod block;
mod color;
mod encode;
mod huffman;
mod idct;
mod markers;
mod plane;
mod qtables;
mod scan;
mod segments;
mod sos;
mod state;
mod zigzag;

use crate::image::Image;

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let state = markers::parse(data)?;
    scan::decode_scan(&state, &data[state.data_start..])
}

pub fn encode(img: &Image, quality: u8) -> Result<Vec<u8>, String> {
    encode::encode(img, quality)
}
