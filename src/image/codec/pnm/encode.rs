use crate::image::Image;

pub fn encode_ppm(img: &Image) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", img.width, img.height).into_bytes();
    out.reserve(img.pixels.len() * 3);
    for p in &img.pixels {
        out.extend_from_slice(&[p.r, p.g, p.b]);
    }
    out
}

pub fn encode_pgm(img: &Image) -> Vec<u8> {
    let mut out = format!("P5\n{} {}\n255\n", img.width, img.height).into_bytes();
    out.reserve(img.pixels.len());
    for p in &img.pixels {
        let g = p.gray().r;
        out.push(g);
    }
    out
}

pub fn encode_pam(img: &Image) -> Vec<u8> {
    let mut out = format!(
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        img.width, img.height
    )
    .into_bytes();
    out.reserve(img.pixels.len() * 4);
    for p in &img.pixels {
        out.extend_from_slice(&[p.r, p.g, p.b, p.a]);
    }
    out
}
