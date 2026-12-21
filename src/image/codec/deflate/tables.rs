pub const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
pub const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
pub const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
pub const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
    13, 13,
];
pub const CL_ORDER: [usize; 19] =
    [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

pub fn fixed_lit_lengths() -> [u8; 288] {
    let mut l = [0u8; 288];
    for x in l.iter_mut().take(144) {
        *x = 8;
    }
    for x in l.iter_mut().take(256).skip(144) {
        *x = 9;
    }
    for x in l.iter_mut().take(280).skip(256) {
        *x = 7;
    }
    for x in l.iter_mut().take(288).skip(280) {
        *x = 8;
    }
    l
}

pub fn fixed_dist_lengths() -> [u8; 32] {
    [5u8; 32]
}

pub fn fixed_lit_code(sym: u16) -> (u32, u8) {
    match sym {
        0..=143 => (0x30 + sym as u32, 8),
        144..=255 => (0x190 + (sym - 144) as u32, 9),
        256..=279 => ((sym - 256) as u32, 7),
        _ => (0xC0 + (sym - 280) as u32, 8),
    }
}

pub fn length_code(len: usize) -> (u16, u8, u16) {
    if len == 258 {
        return (285, 0, 0);
    }
    for i in 0..28 {
        let max = LEN_BASE[i] as usize + ((1usize << LEN_EXTRA[i]) - 1);
        if len <= max {
            return (257 + i as u16, LEN_EXTRA[i], (len - LEN_BASE[i] as usize) as u16);
        }
    }
    (285, 0, 0)
}

pub fn distance_code(dist: usize) -> (u16, u8, u16) {
    for i in 0..30 {
        let max = DIST_BASE[i] as usize + ((1usize << DIST_EXTRA[i]) - 1);
        if dist <= max {
            return (i as u16, DIST_EXTRA[i], (dist - DIST_BASE[i] as usize) as u16);
        }
    }
    (29, 13, 0)
}
