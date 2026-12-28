use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_bombon")
}

fn tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bombon-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn ppm_fixture() -> Vec<u8> {
    let mut v = b"P6\n3 2\n255\n".to_vec();
    for y in 0..2u8 {
        for x in 0..3u8 {
            v.extend_from_slice(&[x * 60, y * 100 + 10, 30]);
        }
    }
    v
}

#[test]
fn cli_help_version_and_errors() {
    let out = Command::new(bin()).arg("--help").output().unwrap();
    assert!(out.status.success());
    let help = String::from_utf8_lossy(&out.stdout);
    assert!(help.contains("bombon") && help.contains("--no-dither") && help.contains("--quality"));
    let out = Command::new(bin()).arg("--version").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("bombon 0.1.0"));
    let out = Command::new(bin()).args(["resize", "--help"]).output().unwrap();
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("--filter"));
    let out = Command::new(bin()).args(["help", "adjust"]).output().unwrap();
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("--auto-levels"));
    let out = Command::new(bin()).args(["ascii", "--nope"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let out = Command::new(bin()).args(["convert", "/no/existe.png", "x.png"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn cli_edit_pipeline_and_ascii() {
    let dir = tmp_dir("pipeline");
    let src = dir.join("in.ppm");
    fs::write(&src, ppm_fixture()).unwrap();
    let png = dir.join("out.png");
    let st = Command::new(bin()).args(["convert"]).arg(&src).arg(&png).status().unwrap();
    assert!(st.success());
    let rot = dir.join("rot.png");
    let st = Command::new(bin())
        .args(["rotate"]).arg(&png).arg(&rot).args(["--degrees", "90"]).status().unwrap();
    assert!(st.success());
    let info = Command::new(bin()).args(["info"]).arg(&rot).output().unwrap();
    assert!(String::from_utf8_lossy(&info.stdout).contains("2x3 png"));
    let ascii = Command::new(bin())
        .args(["ascii"]).arg(&png)
        .args(["-w", "3", "--height", "2", "-m", "blocks", "--no-color"])
        .output().unwrap();
    assert!(ascii.status.success());
    let text = String::from_utf8_lossy(&ascii.stdout);
    assert_eq!(text.lines().count(), 2);
    let html = dir.join("a.html");
    let st = Command::new(bin())
        .args(["ascii"]).arg(&png).args(["-w", "3"]).arg("-o").arg(&html).status().unwrap();
    assert!(st.success());
    let body = fs::read_to_string(&html).unwrap();
    assert!(body.starts_with("<!doctype html>"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_batch_avoids_basename_collisions() {
    let dir = tmp_dir("batch");
    let a = dir.join("same.ppm");
    let b = dir.join("same.pgm");
    fs::write(&a, ppm_fixture()).unwrap();
    let mut pgm = b"P5\n2 1\n255\n".to_vec();
    pgm.extend_from_slice(&[0, 255]);
    fs::write(&b, pgm).unwrap();
    let out = dir.join("out");
    let st = Command::new(bin())
        .args(["ascii", "-w", "2", "--no-color", "-o"])
        .arg(&out)
        .args(["-f", "txt"])
        .arg(&a)
        .arg(&b)
        .status()
        .unwrap();
    assert!(st.success());
    assert!(out.join("same.txt").exists());
    assert!(out.join("same-2.txt").exists());
    let _ = fs::remove_dir_all(&dir);
}
