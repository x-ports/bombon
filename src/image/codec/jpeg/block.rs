use super::bits::Bits;
use super::huffman::HuffTable;
use super::idct::idct;
use super::plane::Plane;
use super::zigzag::ZIGZAG;

pub fn decode_block(
    br: &mut Bits<'_>,
    dc: &HuffTable,
    ac: &HuffTable,
    qt: &[u16; 64],
    pred: &mut i32,
) -> Result<[f32; 64], String> {
    let mut coef = [0f32; 64];
    let t = dc.decode(br)?;
    let diff = br.receive_extend(t)?;
    *pred += diff;
    coef[0] = (*pred * qt[0] as i32) as f32;
    let mut k = 1usize;
    while k < 64 {
        let rs = ac.decode(br)?;
        if rs == 0 {
            break;
        }
        let run = (rs >> 4) as usize;
        let size = (rs & 0x0F) as usize;
        if size == 0 {
            if run == 15 {
                k += 16;
                continue;
            }
            return Err("simbolo AC JPEG invalido".into());
        }
        k += run;
        if k >= 64 {
            return Err("coeficiente AC JPEG desbordado".into());
        }
        let val = br.receive_extend(size as u8)?;
        coef[ZIGZAG[k]] = (val * qt[k] as i32) as f32;
        k += 1;
    }
    Ok(coef)
}

pub fn write_block(plane: &mut Plane, px: usize, py: usize, coef: &[f32; 64]) {
    let block = idct(coef);
    for by in 0..8 {
        let y = py + by;
        if y >= plane.h {
            continue;
        }
        for bx in 0..8 {
            let x = px + bx;
            if x >= plane.w {
                continue;
            }
            plane.data[y * plane.w + x] = block[by * 8 + bx];
        }
    }
}
