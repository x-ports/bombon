use super::state::{Component, Frame};

pub fn seg_len(data: &[u8], pos: usize) -> Result<usize, String> {
    let b = data.get(pos..pos + 2).ok_or("segmento JPEG truncado")?;
    let len = u16::from_be_bytes([b[0], b[1]]) as usize;
    if len < 2 || pos + len > data.len() {
        return Err("longitud de segmento JPEG invalida".into());
    }
    Ok(len)
}

pub fn payload(data: &[u8], pos: usize) -> Result<(&[u8], usize), String> {
    let len = seg_len(data, pos)?;
    Ok((&data[pos + 2..pos + len], pos + len))
}

pub fn parse_sof(data: &[u8], pos: usize, marker: u8) -> Result<(Frame, usize), String> {
    let (p, next) = payload(data, pos)?;
    if p.len() < 6 {
        return Err("SOF JPEG truncado".into());
    }
    if p[0] != 8 {
        return Err("solo JPEG de 8 bits por componente".into());
    }
    let height = u16::from_be_bytes([p[1], p[2]]) as usize;
    let width = u16::from_be_bytes([p[3], p[4]]) as usize;
    if width == 0 || height == 0 {
        return Err("dimensiones JPEG invalidas".into());
    }
    let n = p[5] as usize;
    if !matches!(n, 1 | 3) {
        return Err(format!("JPEG con {n} componentes no soportado"));
    }
    if p.len() < 6 + 3 * n {
        return Err("SOF JPEG truncado".into());
    }
    let mut comps = Vec::with_capacity(n);
    let mut max_h = 0usize;
    let mut max_v = 0usize;
    for i in 0..n {
        let id = p[6 + 3 * i];
        let hv = p[7 + 3 * i];
        let h = (hv >> 4) as usize;
        let v = (hv & 0x0F) as usize;
        let tq = p[8 + 3 * i] as usize;
        if h == 0 || v == 0 || h > 4 || v > 4 || tq >= 4 {
            return Err("componente SOF JPEG invalido".into());
        }
        max_h = max_h.max(h);
        max_v = max_v.max(v);
        comps.push(Component { id, h, v, tq });
    }
    let _ = marker;
    Ok((Frame { width, height, comps, max_h, max_v }, next))
}

pub fn parse_dri(data: &[u8], pos: usize) -> Result<(usize, usize), String> {
    let (p, next) = payload(data, pos)?;
    if p.len() < 2 {
        return Err("DRI JPEG truncado".into());
    }
    Ok((u16::from_be_bytes([p[0], p[1]]) as usize, next))
}
