mod bitwriter;
mod color;
mod dct;
mod huffman;
mod huffman_data;
mod markers;
mod quant;
mod tables;

use crate::image::Image;
use bitwriter::BitWriter;
use color::Planes;
use tables::HuffTables;

pub fn encode(img: &Image, quality: u8) -> Result<Vec<u8>, String> {
    if img.width == 0 || img.height == 0 {
        return Err("imagen vacia".into());
    }
    if img.width > 65535 || img.height > 65535 {
        return Err("imagen demasiado grande para JPEG".into());
    }
    let q = quant::scale_tables(quality.clamp(1, 100));
    let tables = HuffTables::standard();
    let planes = Planes::from_image(img);
    let mut out = markers::headers(img.width, img.height, &q);
    let mut bw = BitWriter::new();
    let mcu_cols = img.width.div_ceil(8);
    let mcu_rows = img.height.div_ceil(8);
    let mut preds = [0i32; 3];
    for my in 0..mcu_rows {
        for mx in 0..mcu_cols {
            for comp in 0..3 {
                let block = planes.block(comp, mx * 8, my * 8);
                let coef = dct::fdct(&block);
                let tid = quant::table_for(comp);
                let zz = quant::quantize(&coef, &q[tid]);
                huffman::encode_block(&mut bw, &tables, tid, &zz, &mut preds[comp]);
            }
        }
    }
    out.extend_from_slice(&bw.finish());
    out.extend_from_slice(&[0xFF, 0xD9]);
    Ok(out)
}
