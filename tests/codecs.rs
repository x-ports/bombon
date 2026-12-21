use bombon::image::codec::{bmp, deflate, png, pnm};
use bombon::image::{Image, Rgba};

fn sample() -> Image {
    let mut img = Image::new(5, 3);
    for y in 0..3 {
        for x in 0..5 {
            img.set(x, y, Rgba::rgb((x * 50) as u8, (y * 80) as u8, (x * y * 20) as u8));
        }
    }
    img
}

#[test]
fn png_roundtrip_rgb() {
    let img = sample();
    let data = png::encode(&img);
    let back = png::decode(&data).unwrap();
    assert_eq!((back.width, back.height), (5, 3));
    assert_eq!(back.pixels, img.pixels);
}

#[test]
fn png_roundtrip_rgba() {
    let mut img = sample();
    img.set(0, 0, Rgba::new(1, 2, 3, 0));
    img.set(1, 0, Rgba::new(4, 5, 6, 128));
    let back = png::decode(&png::encode(&img)).unwrap();
    assert_eq!(back.pixels, img.pixels);
}

#[test]
fn bmp_roundtrip_rgb() {
    let img = sample();
    let back = bmp::decode(&bmp::encode(&img)).unwrap();
    assert_eq!(back.pixels, img.pixels);
}

#[test]
fn pnm_roundtrip_all() {
    let img = sample();
    let ppm = pnm::decode(&pnm::encode_ppm(&img)).unwrap();
    assert_eq!(ppm.pixels, img.pixels);
    let pam = pnm::decode(&pnm::encode_pam(&img)).unwrap();
    assert_eq!(pam.pixels, img.pixels);
    let pgm = pnm::decode(&pnm::encode_pgm(&img)).unwrap();
    assert_eq!(pgm.get(2, 1), img.get(2, 1).gray());
}

#[test]
fn pnm_ascii_decode() {
    let data = b"P3\n2 1\n255\n255 0 0\n0 0 255\n";
    let img = pnm::decode(data).unwrap();
    assert_eq!(img.get(0, 0), Rgba::rgb(255, 0, 0));
    assert_eq!(img.get(1, 0), Rgba::rgb(0, 0, 255));
    let p1 = b"P1\n2 1\n1 0\n";
    let bw = pnm::decode(p1).unwrap();
    assert_eq!(bw.get(0, 0), Rgba::BLACK);
    assert_eq!(bw.get(1, 0), Rgba::WHITE);
}

#[test]
fn deflate_zlib_roundtrip() {
    let mut pseudo = Vec::new();
    let mut v = 12345u32;
    for _ in 0..5000 {
        v = v.wrapping_mul(1103515245).wrapping_add(12345);
        pseudo.push((v >> 16) as u8);
    }
    let cases = [
        Vec::new(),
        vec![0u8; 1000],
        b"abcabcabcabcabcabcabcabc".to_vec(),
        (0..=255u8).cycle().take(4096).collect(),
        pseudo,
    ];
    for data in cases {
        let z = deflate::deflate_zlib(&data);
        assert_eq!(deflate::inflate_zlib(&z).unwrap(), data);
    }
}

#[test]
fn reject_bad_signature() {
    assert!(png::decode(b"not a png").is_err());
    assert!(bmp::decode(b"nope").is_err());
    assert!(pnm::decode(b"P9\n").is_err());
}
