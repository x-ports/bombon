use super::tokens::Cursor;
use crate::image::Image;

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let mut cur = Cursor::new(data);
    let magic = cur.token()?;
    match magic.as_str() {
        "P1" => super::pbm::decode_ascii(&mut cur),
        "P2" => super::gray::decode(&mut cur, VectorMode::Ascii),
        "P3" => super::rgb::decode(&mut cur, VectorMode::Ascii),
        "P4" => super::pbm::decode_binary(&mut cur),
        "P5" => super::gray::decode(&mut cur, VectorMode::Binary),
        "P6" => super::rgb::decode(&mut cur, VectorMode::Binary),
        "P7" => super::pam::decode(&mut cur),
        other => Err(format!("formato PNM no soportado: {other}")),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VectorMode {
    Ascii,
    Binary,
}

pub fn read_usize(cur: &mut Cursor<'_>, what: &str) -> Result<usize, String> {
    let tok = cur.token()?;
    tok.parse::<usize>()
        .map_err(|_| format!("{what} PNM invalido: {tok}"))
}

pub fn read_header(cur: &mut Cursor<'_>) -> Result<(usize, usize, usize), String> {
    let w = read_usize(cur, "ancho")?;
    let h = read_usize(cur, "alto")?;
    let maxval = read_usize(cur, "maxval")?;
    if w == 0 || h == 0 {
        return Err("dimensiones PNM invalidas".into());
    }
    if maxval == 0 || maxval > 65535 {
        return Err(format!("maxval PNM invalido: {maxval}"));
    }
    Ok((w, h, maxval))
}

pub fn next_value(cur: &mut Cursor<'_>, mode: VectorMode, maxval: usize) -> Result<usize, String> {
    match mode {
        VectorMode::Ascii => read_usize(cur, "muestra"),
        VectorMode::Binary => read_sample(cur, maxval),
    }
}

pub fn read_sample(cur: &mut Cursor<'_>, maxval: usize) -> Result<usize, String> {
    if maxval > 255 {
        let b = cur.take(2)?;
        Ok(((b[0] as usize) << 8) | b[1] as usize)
    } else {
        let b = cur.take(1)?;
        Ok(b[0] as usize)
    }
}

pub fn scale(v: usize, maxval: usize) -> u8 {
    if v > maxval {
        return 255;
    }
    if maxval == 255 {
        return v as u8;
    }
    ((v * 255 + maxval / 2) / maxval) as u8
}
