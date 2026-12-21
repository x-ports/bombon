use super::header::{Header, parse};
use crate::image::{Image, Rgba};

fn scale_bits(v: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let bits = (mask >> shift).count_ones();
    let max = if bits >= 32 { u32::MAX } else { (1u32 << bits) - 1 };
    let val = (v & mask) >> shift;
    if bits >= 8 {
        (val >> (bits - 8)) as u8
    } else {
        ((val as u64 * 255 + (max as u64) / 2) / max as u64) as u8
    }
}

fn masked_pixel(h: &Header, raw: u32) -> Rgba {
    if h.masks[0] == 0 && h.masks[1] == 0 && h.masks[2] == 0 {
        return match h.bpp {
            16 => {
                let r = ((raw >> 10) & 31) * 255 / 31;
                let g = ((raw >> 5) & 31) * 255 / 31;
                let b = (raw & 31) * 255 / 31;
                Rgba::rgb(r as u8, g as u8, b as u8)
            }
            _ => Rgba::new((raw & 255) as u8, ((raw >> 8) & 255) as u8, ((raw >> 16) & 255) as u8, 255),
        };
    }
    let a = if h.masks[3] != 0 { scale_bits(raw, h.masks[3]) } else { 255 };
    Rgba::new(
        scale_bits(raw, h.masks[0]),
        scale_bits(raw, h.masks[1]),
        scale_bits(raw, h.masks[2]),
        a,
    )
}

fn decode_row(h: &Header, row: &[u8], y: usize, img: &mut Image) -> Result<(), String> {
    let w = h.width;
    for x in 0..w {
        let c = match h.bpp {
            1 | 4 | 8 => {
                let bit_index = x * h.bpp as usize;
                let byte = row[bit_index / 8];
                let shift = 8 - h.bpp as usize - (bit_index % 8);
                let idx = ((byte >> shift) & ((1u16 << h.bpp) - 1) as u8) as usize;
                let p = h.palette.get(idx).copied().unwrap_or([0, 0, 0]);
                Rgba::rgb(p[0], p[1], p[2])
            }
            16 => {
                let o = x * 2;
                let raw = u16::from_le_bytes([row[o], row[o + 1]]) as u32;
                masked_pixel(h, raw)
            }
            24 => {
                let o = x * 3;
                Rgba::rgb(row[o + 2], row[o + 1], row[o])
            }
            32 => {
                let o = x * 4;
                let raw = u32::from_le_bytes([row[o], row[o + 1], row[o + 2], row[o + 3]]);
                if h.compression == 0 && h.masks[3] == 0 {
                    Rgba::rgb(row[o + 2], row[o + 1], row[o])
                } else {
                    masked_pixel(h, raw)
                }
            }
            _ => unreachable!(),
        };
        img.set(x, y, c);
    }
    Ok(())
}

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let h = parse(data)?;
    if h.compression == 1 || h.compression == 2 {
        return super::rle::decode_rle(&h, data);
    }
    let stride = (h.width * h.bpp as usize).div_ceil(32) * 4;
    let mut img = Image::new(h.width, h.height);
    for fy in 0..h.height {
        let start = h.data_offset + fy * stride;
        let row = data.get(start..start + stride).ok_or("datos BMP truncados")?;
        let y = if h.top_down { fy } else { h.height - 1 - fy };
        decode_row(&h, row, y, &mut img)?;
    }
    Ok(img)
}
