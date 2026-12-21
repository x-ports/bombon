use bombon::image::ops::adjust::{Adjust, adjust};
use bombon::image::ops::area::area;
use bombon::image::ops::blur::blur;
use bombon::image::ops::crop::crop;
use bombon::image::ops::flip::flip;
use bombon::image::ops::grayscale::grayscale;
use bombon::image::ops::invert::invert;
use bombon::image::ops::rotate::rotate;
use bombon::image::{Image, Rgba};

fn grid() -> Image {
    let mut img = Image::new(3, 2);
    for y in 0..2 {
        for x in 0..3 {
            img.set(x, y, Rgba::rgb((x * 60) as u8, (y * 100 + 10) as u8, 30));
        }
    }
    img
}

#[test]
fn rotate_and_flip() {
    let img = grid();
    let r90 = rotate(&img, 90).unwrap();
    assert_eq!((r90.width, r90.height), (2, 3));
    assert_eq!(r90.get(0, 0), img.get(0, 1));
    assert_eq!(r90.get(1, 2), img.get(2, 0));
    let r270 = rotate(&img, -90).unwrap();
    assert_eq!(r270.get(0, 0), img.get(2, 0));
    let r180 = rotate(&img, 180).unwrap();
    assert_eq!(r180.get(0, 0), img.get(2, 1));
    assert!(rotate(&img, 45).is_err());
    let fh = flip(&img, true, false);
    assert_eq!(fh.get(0, 0), img.get(2, 0));
    let fv = flip(&img, false, true);
    assert_eq!(fv.get(0, 0), img.get(0, 1));
}

#[test]
fn crop_and_resize() {
    let img = grid();
    let c = crop(&img, 1, 0, 2, 2).unwrap();
    assert_eq!((c.width, c.height), (2, 2));
    assert_eq!(c.get(0, 0), img.get(1, 0));
    assert!(crop(&img, 2, 1, 2, 1).is_err());
    let n = bombon::image::ops::resize::resize(&img, 2, 1, bombon::image::ops::resize::Filter::Nearest);
    assert_eq!(n.get(0, 0), img.get(0, 0));
    assert_eq!(n.get(1, 0), img.get(1, 0));
}

#[test]
fn go_compatible_area() {
    let mut img = Image::new(2, 1);
    img.set(0, 0, Rgba::rgb(128, 0, 0));
    img.set(1, 0, Rgba::rgb(129, 0, 0));
    let out = area(&img, 1, 1);
    assert_eq!(out.get(0, 0).r, 129);
}

#[test]
fn gray_invert_adjust_blur() {
    let mut img = Image::new(1, 1);
    img.set(0, 0, Rgba::rgb(100, 128, 128));
    let mut g = img.clone();
    grayscale(&mut g);
    assert_eq!(g.get(0, 0), Rgba::rgb(122, 122, 122));
    let mut i = img.clone();
    invert(&mut i);
    assert_eq!(i.get(0, 0), Rgba::rgb(155, 127, 127));
    let mut a = img.clone();
    adjust(&mut a, &Adjust { contrast: 2.0, ..Adjust::default() });
    assert_eq!(a.get(0, 0), Rgba::rgb(72, 128, 128));
    let mut line = Image::new(3, 1);
    line.set(0, 0, Rgba::rgb(0, 0, 0));
    line.set(1, 0, Rgba::rgb(90, 0, 0));
    line.set(2, 0, Rgba::rgb(180, 0, 0));
    let b = blur(&line, 1).unwrap();
    assert_eq!(b.get(0, 0).r, 30);
    assert_eq!(b.get(1, 0).r, 90);
    assert_eq!(b.get(2, 0).r, 150);
}
