pub struct Header {
    pub width: usize,
    pub height: usize,
    pub bpp: u16,
    pub compression: u32,
    pub data_offset: usize,
    pub palette: Vec<[u8; 3]>,
    pub masks: [u32; 4],
    pub top_down: bool,
}

fn u16le(d: &[u8], o: usize) -> Result<u16, String> {
    let b = d.get(o..o + 2).ok_or("BMP truncado")?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32le(d: &[u8], o: usize) -> Result<u32, String> {
    let b = d.get(o..o + 4).ok_or("BMP truncado")?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn i32le(d: &[u8], o: usize) -> Result<i32, String> {
    Ok(u32le(d, o)? as i32)
}

pub fn parse(data: &[u8]) -> Result<Header, String> {
    if data.len() < 54 || &data[0..2] != b"BM" {
        return Err("BMP invalido o truncado".into());
    }
    let data_offset = u32le(data, 10)? as usize;
    let dib_size = u32le(data, 14)? as usize;
    if dib_size < 40 || 14 + dib_size > data.len() {
        return Err("cabecera DIB no soportada".into());
    }
    let width = i32le(data, 18)?;
    let raw_h = i32le(data, 22)?;
    if width <= 0 || raw_h == 0 {
        return Err("dimensiones BMP invalidas".into());
    }
    let top_down = raw_h < 0;
    let height = raw_h.unsigned_abs() as usize;
    let bpp = u16le(data, 28)?;
    let compression = u32le(data, 30)?;
    if !matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) {
        return Err(format!("BMP bpp no soportado: {bpp}"));
    }
    if !matches!(compression, 0 | 1 | 2 | 3 | 6) {
        return Err(format!("BMP comprimido no soportado ({compression})"));
    }
    if (compression == 1 && bpp != 8) || (compression == 2 && bpp != 4) {
        return Err("compresion BMP RLE incompatible con bpp".into());
    }
    let colors_used = u32le(data, 46)? as usize;
    let mut masks = match (bpp, compression) {
        (16, 0) => [0x7C00, 0x03E0, 0x001F, 0],
        (32, 0) => [0x00FF0000, 0x0000FF00, 0x000000FF, 0],
        _ => [0, 0, 0, 0],
    };
    if compression == 3 || compression == 6 {
        let mo = if dib_size >= 52 { 54 } else { 54 };
        if dib_size >= 52 && 54 + 12 <= data.len() {
            masks[0] = u32le(data, 54)?;
            masks[1] = u32le(data, 58)?;
            masks[2] = u32le(data, 62)?;
            if dib_size >= 56 && 66 + 4 <= data.len() {
                masks[3] = u32le(data, 66)?;
            }
        } else if mo + 12 <= data.len() {
            masks[0] = u32le(data, 54)?;
            masks[1] = u32le(data, 58)?;
            masks[2] = u32le(data, 62)?;
        }
    }
    let mut palette = Vec::new();
    if bpp <= 8 {
        let po = 14 + dib_size;
        let n = if colors_used > 0 { colors_used } else { 1usize << bpp };
        let n = n.min(256).min(data.len().saturating_sub(po) / 4);
        for i in 0..n {
            let o = po + i * 4;
            palette.push([data[o + 2], data[o + 1], data[o]]);
        }
    }
    if data_offset >= data.len() || data_offset < 14 + dib_size {
        return Err("offset de datos BMP invalido".into());
    }
    Ok(Header { width: width as usize, height, bpp, compression, data_offset, palette, masks, top_down })
}
