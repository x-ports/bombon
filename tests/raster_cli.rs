use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_bombon")
}

fn tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bombon-raster-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn ppm_fixture() -> Vec<u8> {
    let mut v = b"P6\n4 4\n255\n".to_vec();
    for y in 0..4u8 {
        for x in 0..4u8 {
            v.extend_from_slice(&[x * 60, y * 60, 128]);
        }
    }
    v
}

#[test]
fn cli_raster_export_png_and_jpg() {
    let dir = tmp_dir("export");
    let src = dir.join("in.ppm");
    fs::write(&src, ppm_fixture()).unwrap();
    let png = dir.join("blocks.png");
    let st = Command::new(bin())
        .args(["ascii", "-m", "blocks", "-w", "8", "--color", "--px", "128", "-o"])
        .arg(&png)
        .arg(&src)
        .status()
        .unwrap();
    assert!(st.success());
    let head = fs::read(&png).unwrap();
    assert_eq!(&head[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    let jpg = dir.join("jp.jpg");
    let st = Command::new(bin())
        .args(["ascii", "-m", "japanese", "-w", "4", "--color", "--px", "128", "--quality", "85", "-o"])
        .arg(&jpg)
        .arg(&src)
        .status()
        .unwrap();
    assert!(st.success());
    let head = fs::read(&jpg).unwrap();
    assert_eq!(&head[0..2], &[0xFF, 0xD8]);
    assert_eq!(&head[head.len() - 2..], &[0xFF, 0xD9]);
    let st = Command::new(bin())
        .args(["ascii", "-m", "blocks", "-w", "8", "-f", "png"])
        .arg(&src)
        .output()
        .unwrap();
    assert_eq!(st.status.code(), Some(2));
    let _ = fs::remove_dir_all(&dir);
}
