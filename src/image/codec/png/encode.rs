use super::filter::{apply, score};
use crate::image::codec::checksum::crc32;
use crate::image::codec::deflate::deflate_zlib;
use crate::image::raster::Image;

fn put_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn encode(img: &Image) -> Vec<u8> {
    let has_alpha = img.pixels.iter().any(|p| p.a != 255);
    let ch = if has_alpha { 4usize } else { 3usize };
    let color_type = if has_alpha { 6u8 } else { 2u8 };
    let w = img.width;
    let h = img.height;
    let mut raw = Vec::with_capacity(h * (1 + w * ch));
    let mut row = vec![0u8; w * ch];
    let mut prev = vec![0u8; w * ch];
    let mut candidates: Vec<Vec<u8>> = Vec::new();
    for y in 0..h {
        for (x, p) in img.pixels[y * w..(y + 1) * w].iter().enumerate() {
            let o = x * ch;
            row[o] = p.r;
            row[o + 1] = p.g;
            row[o + 2] = p.b;
            if has_alpha {
                row[o + 3] = p.a;
            }
        }
        candidates.clear();
        for ft in 0..=4u8 {
            let mut filtered = vec![0u8; row.len()];
            apply(ft, &row, &prev, ch, &mut filtered);
            candidates.push(filtered);
        }
        let best = candidates
            .iter()
            .enumerate()
            .min_by_key(|(_, f)| score(f))
            .map(|(i, _)| i)
            .unwrap_or(0);
        raw.push(best as u8);
        raw.extend_from_slice(&candidates[best]);
        prev.copy_from_slice(&row);
    }
    let idat = deflate_zlib(&raw);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.push(8);
    ihdr.push(color_type);
    ihdr.extend_from_slice(&[0, 0, 0]);
    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    put_chunk(&mut out, b"IHDR", &ihdr);
    put_chunk(&mut out, b"IDAT", &idat);
    put_chunk(&mut out, b"IEND", &[]);
    out
}
