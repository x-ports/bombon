pub struct LsbBits<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> LsbBits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    pub fn read(&mut self, n: u8) -> Option<u16> {
        let total = self.data.len() * 8;
        if self.bit + n as usize > total {
            return None;
        }
        let mut v = 0u16;
        for i in 0..n {
            let idx = self.bit + i as usize;
            let b = (self.data[idx / 8] >> (idx % 8)) & 1;
            v |= (b as u16) << i;
        }
        self.bit += n as usize;
        Some(v)
    }
}
