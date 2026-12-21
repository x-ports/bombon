use super::decode::scale;
use super::tokens::Cursor;
use crate::image::{Image, Rgba};

pub fn decode(cur: &mut Cursor<'_>) -> Result<Image, String> {
    let mut width = 0usize;
    let mut height = 0usize;
    let mut depth = 0usize;
    let mut maxval = 0usize;
    loop {
        let line = cur.line()?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            if cur.peek().is_none() {
                return Err("PAM sin ENDHDR".into());
            }
            continue;
        }
        if line == "ENDHDR" {
            break;
        }
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or("");
        let val = parts.next().unwrap_or("");
        match key {
            "WIDTH" => width = parse_usize(val, key)?,
            "HEIGHT" => height = parse_usize(val, key)?,
            "DEPTH" => depth = parse_usize(val, key)?,
            "MAXVAL" => maxval = parse_usize(val, key)?,
            "TUPLTYPE" | "ENDHDR" => {}
            _ => {}
        }
    }
    if width == 0 || height == 0 || !(1..=4).contains(&depth) {
        return Err("cabecera PAM invalida".into());
    }
    if maxval == 0 || maxval > 65535 {
        return Err("maxval PAM invalido".into());
    }
    let mut img = Image::new(width, height);
    let mut samples = Vec::with_capacity(depth);
    for y in 0..height {
        for x in 0..width {
            samples.clear();
            for _ in 0..depth {
                samples.push(scale(read_pam_sample(cur, maxval)?, maxval));
            }
            let c = match depth {
                1 => Rgba::rgb(samples[0], samples[0], samples[0]),
                2 => Rgba::rgb(samples[0], samples[0], samples[0]).with_alpha(samples[1]),
                3 => Rgba::rgb(samples[0], samples[1], samples[2]),
                _ => Rgba::new(samples[0], samples[1], samples[2], samples[3]),
            };
            img.set(x, y, c);
        }
    }
    Ok(img)
}

fn parse_usize(s: &str, what: &str) -> Result<usize, String> {
    s.parse::<usize>().map_err(|_| format!("{what} PAM invalido"))
}

fn read_pam_sample(cur: &mut Cursor<'_>, maxval: usize) -> Result<usize, String> {
    if maxval > 255 {
        let b = cur.take(2)?;
        Ok(((b[0] as usize) << 8) | b[1] as usize)
    } else {
        let b = cur.take(1)?;
        Ok(b[0] as usize)
    }
}

trait WithAlpha {
    fn with_alpha(self, a: u8) -> Self;
}

impl WithAlpha for Rgba {
    fn with_alpha(self, a: u8) -> Self {
        Rgba::new(self.r, self.g, self.b, a)
    }
}
