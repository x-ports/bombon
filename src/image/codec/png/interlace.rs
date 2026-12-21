use super::info::PngInfo;
use super::pixels::decode_rows;
use super::sample::channels;
use super::unfilter::unfilter;

const X0: [usize; 7] = [0, 4, 0, 2, 0, 1, 0];
const Y0: [usize; 7] = [0, 0, 4, 0, 2, 0, 1];
const DX: [usize; 7] = [8, 8, 4, 4, 2, 2, 1];
const DY: [usize; 7] = [8, 8, 8, 4, 4, 2, 2];

fn pass_size(full: usize, origin: usize, step: usize) -> usize {
    if full <= origin {
        0
    } else {
        (full - origin + step - 1) / step
    }
}

pub fn decode_interlaced(raw: &[u8], info: &PngInfo) -> Result<Vec<crate::image::Rgba>, String> {
    let ch = channels(info.color_type)?;
    let bpp = ch * info.bit_depth as usize;
    let mut canvas = vec![crate::image::Rgba::new(0, 0, 0, 255); info.width * info.height];
    let mut pos = 0usize;
    for p in 0..7 {
        let pw = pass_size(info.width, X0[p], DX[p]);
        let ph = pass_size(info.height, Y0[p], DY[p]);
        if pw == 0 || ph == 0 {
            continue;
        }
        let row_bytes = (pw * bpp).div_ceil(8);
        let need = ph * (row_bytes + 1);
        let slice = raw.get(pos..pos + need).ok_or("PNG entrelazado truncado")?;
        pos += need;
        let filtered = unfilter(slice, pw, ph, bpp)?;
        let pixels = decode_rows(&filtered, pw, ph, info)?;
        for py in 0..ph {
            for px in 0..pw {
                let x = X0[p] + px * DX[p];
                let y = Y0[p] + py * DY[p];
                canvas[y * info.width + x] = pixels[py * pw + px];
            }
        }
    }
    Ok(canvas)
}
