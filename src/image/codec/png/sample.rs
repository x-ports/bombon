use super::info::PngInfo;

pub fn channels(color_type: u8) -> Result<usize, String> {
    match color_type {
        0 | 3 => Ok(1),
        2 => Ok(3),
        4 => Ok(2),
        6 => Ok(4),
        _ => Err("tipo de color PNG invalido".into()),
    }
}

pub fn sample(row: &[u8], idx: usize, depth: u8) -> u16 {
    match depth {
        8 => row.get(idx).copied().unwrap_or(0) as u16,
        16 => {
            let o = idx * 2;
            u16::from_be_bytes([row[o], row[o + 1]])
        }
        _ => {
            let bit = idx * depth as usize;
            let byte = row[bit / 8];
            let shift = 8 - depth as usize - (bit % 8);
            let mask = (1u16 << depth) - 1;
            ((byte >> shift) as u16) & mask
        }
    }
}

pub fn to8(v: u16, depth: u8) -> u8 {
    match depth {
        16 => (v >> 8) as u8,
        8 => v as u8,
        _ => {
            let max = (1u32 << depth) - 1;
            ((v as u32 * 255 + max / 2) / max) as u8
        }
    }
}

pub fn trns_u16(trns: &[u8], at: usize) -> Option<u16> {
    let b = trns.get(at..at + 2)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

pub fn rgb_transparent(info: &PngInfo, r: u16, g: u16, b: u16) -> bool {
    info.trns.len() >= 6
        && trns_u16(&info.trns, 0) == Some(r)
        && trns_u16(&info.trns, 2) == Some(g)
        && trns_u16(&info.trns, 4) == Some(b)
}
