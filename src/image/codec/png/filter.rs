fn paeth(a: i32, b: i32, c: i32) -> i32 {
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn predictor(ft: u8, a: u8, b: u8, c: u8) -> u8 {
    match ft {
        0 => 0,
        1 => a,
        2 => b,
        3 => ((a as u16 + b as u16) / 2) as u8,
        _ => paeth(a as i32, b as i32, c as i32) as u8,
    }
}

pub fn apply(ft: u8, row: &[u8], prev: &[u8], bpp: usize, out: &mut [u8]) {
    for i in 0..row.len() {
        let a = if i >= bpp { row[i - bpp] } else { 0 };
        let b = prev[i];
        let c = if i >= bpp { prev[i - bpp] } else { 0 };
        out[i] = row[i].wrapping_sub(predictor(ft, a, b, c));
    }
}

pub fn score(data: &[u8]) -> u64 {
    data.iter().map(|&b| (b as i8).unsigned_abs() as u64).sum()
}
