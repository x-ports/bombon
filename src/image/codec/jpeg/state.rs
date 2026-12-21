pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub comps: Vec<Component>,
    pub max_h: usize,
    pub max_v: usize,
}

#[derive(Clone)]
pub struct Component {
    pub id: u8,
    pub h: usize,
    pub v: usize,
    pub tq: usize,
}

pub struct ScanComp {
    pub comp: usize,
    pub dc: usize,
    pub ac: usize,
}

pub struct ScanInfo {
    pub comps: Vec<ScanComp>,
}

pub struct State {
    pub quant: Vec<Option<[u16; 64]>>,
    pub dc: Vec<Option<HuffTable>>,
    pub ac: Vec<Option<HuffTable>>,
    pub frame: Option<Frame>,
    pub restart: usize,
    pub scan: Option<ScanInfo>,
    pub data_start: usize,
}

use super::huffman::HuffTable;

impl State {
    pub fn new() -> Self {
        Self {
            quant: vec![None, None, None, None],
            dc: vec![None, None, None, None],
            ac: vec![None, None, None, None],
            frame: None,
            restart: 0,
            scan: None,
            data_start: 0,
        }
    }
}
