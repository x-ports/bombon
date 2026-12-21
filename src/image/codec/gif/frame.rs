use super::lzw;
use super::reader::{Reader, read_subblocks};
use crate::image::{Image, Rgba};

pub fn table_size(packed: u8) -> usize {
    2usize << (packed & 7)
}

fn interlace_map(h: usize, interlaced: bool) -> Vec<usize> {
    if !interlaced {
        return (0..h).collect();
    }
    let mut map = vec![0usize; h];
    let mut src = 0usize;
    for (start, step) in [(0usize, 8usize), (4, 8), (2, 4), (1, 2)] {
        let mut y = start;
        while y < h {
            map[y] = src;
            src += 1;
            y += step;
        }
    }
    map
}

pub fn decode_frame(
    r: &mut Reader<'_>,
    sw: usize,
    sh: usize,
    gct: Option<&[[u8; 3]]>,
    transparent: Option<u8>,
) -> Result<Image, String> {
    let left = r.u16le()? as usize;
    let top = r.u16le()? as usize;
    let fw = r.u16le()? as usize;
    let fh = r.u16le()? as usize;
    if fw == 0 || fh == 0 {
        return Err("fotograma GIF vacio".into());
    }
    let ipacked = r.u8()?;
    let lct = if ipacked & 0x80 != 0 {
        Some(r.color_table(table_size(ipacked))?)
    } else {
        None
    };
    let palette = lct.as_deref().or(gct).ok_or("GIF sin paleta de color")?;
    let interlaced = ipacked & 0x40 != 0;
    let min_code_size = r.u8()?;
    let payload = read_subblocks(r)?;
    let indices = lzw::decode(&payload, min_code_size, fw * fh)?;
    let map = interlace_map(fh, interlaced);
    let mut canvas = vec![Rgba::new(0, 0, 0, 0); sw * sh];
    for y in 0..fh {
        let src_row = map[y];
        for x in 0..fw {
            let idx = indices[src_row * fw + x];
            if Some(idx) == transparent {
                continue;
            }
            let p = palette.get(idx as usize).copied().unwrap_or([0, 0, 0]);
            let dx = left + x;
            let dy = top + y;
            if dx < sw && dy < sh {
                canvas[dy * sw + dx] = Rgba::rgb(p[0], p[1], p[2]);
            }
        }
    }
    Ok(Image::from_pixels(sw, sh, canvas))
}
