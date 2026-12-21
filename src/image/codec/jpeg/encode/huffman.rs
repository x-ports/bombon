use super::bitwriter::BitWriter;
use super::tables::HuffTables;

pub fn category(v: i32) -> u8 {
    let a = v.unsigned_abs();
    if a == 0 { 0 } else { (32 - a.leading_zeros()) as u8 }
}

pub fn write_amplitude(bw: &mut BitWriter, v: i32, cat: u8) {
    if cat == 0 {
        return;
    }
    let bits = if v >= 0 { v as u32 } else { (v + (1 << cat) - 1) as u32 };
    bw.write(bits, cat);
}

pub fn encode_block(
    bw: &mut BitWriter,
    tables: &HuffTables,
    table_id: usize,
    zz: &[i32; 64],
    pred: &mut i32,
) {
    let dc = zz[0];
    let diff = dc - *pred;
    *pred = dc;
    let cat = category(diff);
    let (code, len) = tables.dc[table_id].get(cat);
    bw.write(code, len);
    write_amplitude(bw, diff, cat);
    let mut run = 0usize;
    for k in 1..64 {
        let v = zz[k];
        if v == 0 {
            run += 1;
            continue;
        }
        while run >= 16 {
            let (c, l) = tables.ac[table_id].get(0xF0);
            bw.write(c, l);
            run -= 16;
        }
        let s = category(v);
        let sym = ((run as u8) << 4) | s;
        let (c, l) = tables.ac[table_id].get(sym);
        bw.write(c, l);
        write_amplitude(bw, v, s);
        run = 0;
    }
    if run > 0 {
        let (c, l) = tables.ac[table_id].get(0x00);
        bw.write(c, l);
    }
}
