use bombon::ascii::convert::convert;
use bombon::ascii::options::Options;
use bombon::ascii::render::{Format, render};
use bombon::image::{Image, Rgba};

fn blocks_image() -> Image {
    let mut img = Image::new(2, 4);
    for y in 0..4 {
        for x in 0..2 {
            let c = if y < 2 { Rgba::WHITE } else { Rgba::BLACK };
            img.set(x, y, c);
        }
    }
    img
}

fn opts(mode: &str, width: usize, height: usize) -> Options {
    Options { mode: mode.into(), width, height, ..Options::default() }
}

#[test]
fn ramp_threshold_invert_and_custom() {
    let mut black = Image::new(2, 2);
    black.set(0, 0, Rgba::WHITE);
    let g = convert(&black, &opts("ascii", 2, 2));
    assert_eq!(render(&g, Format::Txt, false, "t"), "$\n\n");
    let inv = Options { invert: true, ..opts("ascii", 2, 2) };
    let gi = convert(&black, &inv);
    assert_eq!(render(&gi, Format::Txt, false, "t"), " $\n$$\n");
    let custom = Options { ramp: " .#".into(), ..opts("ascii", 1, 1) };
    let gc = convert(&Image::filled(1, 1, Rgba::WHITE), &custom);
    assert_eq!(render(&gc, Format::Txt, false, "t"), "#\n");
    let gray = Image::filled(1, 1, Rgba::rgb(128, 128, 128));
    let thr = Options { threshold: 127, ..opts("blocks", 1, 1) };
    assert_eq!(render(&convert(&gray, &thr), Format::Txt, false, "t"), "█\n");
    let thr_default = Options { threshold: 128, ..opts("blocks", 1, 1) };
    assert_eq!(render(&convert(&gray, &thr_default), Format::Txt, false, "t"), "\n");
}

#[test]
fn half_quad_braille_and_color() {
    let g = convert(&blocks_image(), &opts("blocks", 2, 2));
    assert_eq!(render(&g, Format::Txt, false, "t"), "██\n\n");
    let color = Options { color: true, ..opts("blocks", 2, 2) };
    let gc = convert(&blocks_image(), &color);
    let ansi = render(&gc, Format::Term, true, "t");
    assert!(ansi.contains("\x1b[38;2;255;255;255m"));
    assert!(ansi.contains("\x1b[48;2;255;255;255m"));
    let mut q = Image::new(4, 4);
    for y in 0..2 {
        for x in 0..2 {
            q.set(x, y, Rgba::WHITE);
            q.set(x + 2, y + 2, Rgba::WHITE);
        }
    }
    let gq = convert(&q, &opts("quad", 1, 1));
    assert_eq!(render(&gq, Format::Txt, false, "t"), "▚\n");
    let mut br = Image::new(2, 4);
    br.set(0, 0, Rgba::WHITE);
    br.set(1, 3, Rgba::WHITE);
    let gb = convert(&br, &opts("braille", 1, 1));
    assert_eq!(render(&gb, Format::Txt, false, "t"), "⢁\n");
}

#[test]
fn braille_auto_levels_and_color_bg() {
    let mut dark = Image::new(2, 4);
    for y in 0..4 {
        for x in 0..2 {
            let v = (10 + y * 10 + x * 5) as u8;
            dark.set(x, y, Rgba::rgb(v, v, v));
        }
    }
    let plain = convert(&dark, &Options { dither: false, ..opts("braille", 1, 1) });
    assert_ne!(render(&plain, Format::Txt, false, "t"), "\u{2800}\n");
    let color = convert(&dark, &Options { color: true, dither: false, ..opts("braille", 1, 1) });
    assert!(color.cells[0].has_bg);
    let cjk = convert(&dark, &Options { color: true, ..opts("japanese", 1, 1) });
    assert!(cjk.cells[0].has_bg);
}

#[test]
fn html_and_tone() {
    let g = convert(&blocks_image(), &opts("blocks", 2, 2));
    let html = render(&g, Format::Html, true, "a<b>.png");
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("<title>a&lt;b&gt;.png</title>"));
    assert!(html.contains("<span style=\"color:#"));
    assert!(html.contains("background:#"));
    let mut dark = Image::filled(4, 4, Rgba::rgb(10, 10, 10));
    dark.set(0, 0, Rgba::rgb(200, 200, 200));
    let a = convert(&dark, &opts("short", 4, 4));
    let b = convert(&dark, &Options { contrast: true, ..opts("short", 4, 4) });
    assert_ne!(render(&a, Format::Txt, false, "t"), render(&b, Format::Txt, false, "t"));
}
