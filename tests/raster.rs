use bombon::ascii::convert::convert;
use bombon::ascii::mode::mode_by_name;
use bombon::ascii::options::Options;
use bombon::ascii::raster::{self, RasterOptions, Target, parse_bg, parse_px};
use bombon::image::codec::{jpeg, png};
use bombon::image::{Image, Rgba};

fn opts(mode: &str, w: usize, h: usize) -> Options {
    Options { mode: mode.into(), width: w, height: h, color: true, ..Options::default() }
}

fn ropts(target: Target, cover: bool) -> RasterOptions {
    RasterOptions { color: true, bg: Rgba::BLACK, target, cover }
}

#[test]
fn parse_px_and_bg() {
    assert_eq!(parse_px("").unwrap(), Target::Native);
    assert_eq!(parse_px("1920").unwrap(), Target::Width(1920));
    assert_eq!(parse_px("3840x2160!").unwrap(), Target::Canvas(3840, 2160));
    assert!(parse_px("0").is_err());
    assert!(parse_px("1x2x3").is_err());
    assert_eq!(parse_bg("#abc").unwrap(), Rgba::rgb(170, 187, 204));
    assert_eq!(parse_bg("#112233").unwrap(), Rgba::rgb(17, 34, 51));
    assert_eq!(parse_bg("white").unwrap(), Rgba::WHITE);
    assert!(parse_bg("#zz").is_err());
}

#[test]
fn blocks_raster_geometry_and_png() {
    let mut img = Image::new(4, 4);
    for y in 0..4 {
        for x in 0..4 {
            img.set(x, y, if y < 2 { Rgba::WHITE } else { Rgba::BLACK });
        }
    }
    let grid = convert(&img, &opts("blocks", 4, 1));
    let mode = mode_by_name("blocks");
    let out = raster::render(&grid, &mode, &ropts(Target::Native, false)).unwrap();
    assert_eq!((out.width, out.height), (64, 32));
    assert_eq!(out.get(0, 0), Rgba::WHITE);
    assert_eq!(out.get(0, 16), Rgba::BLACK);
    assert!(out.pixels.iter().all(|p| p.a == 255));
    let back = png::decode(&png::encode(&out)).unwrap();
    assert_eq!(back.pixels, out.pixels);
}

#[test]
fn japanese_raster_color_and_canvas() {
    let img = Image::filled(2, 2, Rgba::rgb(200, 100, 50));
    let grid = convert(&img, &opts("japanese", 2, 2));
    let mode = mode_by_name("japanese");
    let out = raster::render(&grid, &mode, &ropts(Target::Native, false)).unwrap();
    assert_eq!((out.width, out.height), (64, 64));
    assert!(out.pixels.iter().all(|p| p.a == 255));
    let avg_lum: f64 = out.pixels.iter().map(|p| p.luminance()).sum::<f64>()
        / out.pixels.len() as f64;
    assert!((95.0..=125.0).contains(&avg_lum), "lum media {avg_lum}");
    assert!(out.pixels.iter().any(|p| p.r > p.g && p.g > p.b));
    let fit = raster::render(&grid, &mode, &ropts(Target::Canvas(100, 100), false)).unwrap();
    assert_eq!((fit.width, fit.height), (100, 100));
    let cov = raster::render(&grid, &mode, &ropts(Target::Canvas(100, 100), true)).unwrap();
    assert_eq!((cov.width, cov.height), (100, 100));
    let bg = RasterOptions { color: true, bg: Rgba::rgb(1, 2, 3), ..ropts(Target::Canvas(120, 100), false) };
    let padded = raster::render(&grid, &mode, &bg).unwrap();
    assert_eq!((padded.width, padded.height), (120, 100));
    assert_eq!(padded.get(0, 0), Rgba::rgb(1, 2, 3));
}

#[test]
fn jpeg_encoder_with_raster_image() {
    let mut img = Image::new(32, 24);
    for y in 0..24 {
        for x in 0..32 {
            img.set(x, y, Rgba::rgb((x * 8) as u8, (y * 10) as u8, 120));
        }
    }
    let data = jpeg::encode(&img, 92).unwrap();
    assert_eq!(&data[0..2], &[0xFF, 0xD8]);
    assert_eq!(&data[data.len() - 2..], &[0xFF, 0xD9]);
    let back = jpeg::decode(&data).unwrap();
    assert_eq!((back.width, back.height), (32, 24));
    let err: u64 = back
        .pixels
        .iter()
        .zip(&img.pixels)
        .map(|(a, b)| {
            let dr = (a.r as i32 - b.r as i32).unsigned_abs() as u64;
            let dg = (a.g as i32 - b.g as i32).unsigned_abs() as u64;
            let db = (a.b as i32 - b.b as i32).unsigned_abs() as u64;
            dr + dg + db
        })
        .sum();
    assert!(err / (32 * 24 * 3) < 8);
}
