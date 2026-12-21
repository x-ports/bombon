use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::{grayscale, invert};

pub fn run_gray(args: &[String]) -> CmdResult {
    run_io(args, "grayscale", &[], &[], |img, _| {
        let mut out = img.clone();
        grayscale::grayscale(&mut out);
        Ok(out)
    })
}

pub fn run_invert(args: &[String]) -> CmdResult {
    run_io(args, "invert", &[], &[], |img, _| {
        let mut out = img.clone();
        invert::invert(&mut out);
        Ok(out)
    })
}
