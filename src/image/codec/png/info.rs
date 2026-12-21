pub struct PngInfo {
    pub width: usize,
    pub height: usize,
    pub bit_depth: u8,
    pub color_type: u8,
    pub interlace: u8,
    pub palette: Vec<[u8; 3]>,
    pub trns: Vec<u8>,
    pub idat: Vec<u8>,
}

pub struct Ihdr {
    pub width: usize,
    pub height: usize,
    pub bit_depth: u8,
    pub color_type: u8,
    pub interlace: u8,
}

pub fn be_u32(d: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

fn valid_depth(color: u8, depth: u8) -> bool {
    match color {
        0 => matches!(depth, 1 | 2 | 4 | 8 | 16),
        2 | 4 | 6 => matches!(depth, 8 | 16),
        3 => matches!(depth, 1 | 2 | 4 | 8),
        _ => false,
    }
}

pub fn parse_ihdr(body: &[u8]) -> Result<Ihdr, String> {
    if body.len() != 13 {
        return Err("IHDR invalido".into());
    }
    let width = be_u32(body, 0) as usize;
    let height = be_u32(body, 4) as usize;
    let bit_depth = body[8];
    let color_type = body[9];
    if body[10] != 0 || body[11] != 0 {
        return Err("compresion/filtro PNG no soportado".into());
    }
    let interlace = body[12];
    if width == 0 || height == 0 || interlace > 1 {
        return Err("dimensiones/interlazado PNG invalidos".into());
    }
    if !valid_depth(color_type, bit_depth) {
        return Err("color/tipo de bit PNG no soportado".into());
    }
    Ok(Ihdr { width, height, bit_depth, color_type, interlace })
}
