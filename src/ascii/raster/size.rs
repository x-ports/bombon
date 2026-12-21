#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Native,
    Width(usize),
    Canvas(usize, usize),
}

fn parse_dim(s: &str, spec: &str) -> Result<usize, String> {
    let v = s
        .trim()
        .parse::<usize>()
        .map_err(|_| format!("tamano invalido en --px: {spec}"))?;
    if v == 0 || v > 16384 {
        return Err(format!("tamano fuera de rango en --px: {spec}"));
    }
    Ok(v)
}

pub fn parse_px(spec: &str) -> Result<Target, String> {
    let s = spec.trim();
    let s = s.strip_suffix('!').unwrap_or(s).to_lowercase();
    if s.is_empty() {
        return Ok(Target::Native);
    }
    let parts: Vec<&str> = s.split('x').collect();
    match parts.len() {
        1 => Ok(Target::Width(parse_dim(parts[0], spec)?)),
        2 => Ok(Target::Canvas(
            parse_dim(parts[0], spec)?,
            parse_dim(parts[1], spec)?,
        )),
        _ => Err(format!("tamano invalido en --px: {spec} (usa ANCHO o ANCHOxALTO)")),
    }
}
