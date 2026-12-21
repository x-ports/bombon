pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn u8(&mut self) -> Result<u8, String> {
        let b = *self.data.get(self.pos).ok_or("GIF truncado")?;
        self.pos += 1;
        Ok(b)
    }

    pub fn u16le(&mut self) -> Result<u16, String> {
        let a = self.u8()?;
        let b = self.u8()?;
        Ok(u16::from_le_bytes([a, b]))
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).ok_or("GIF truncado")?;
        let s = self.data.get(self.pos..end).ok_or("GIF truncado")?;
        self.pos = end;
        Ok(s)
    }

    pub fn color_table(&mut self, count: usize) -> Result<Vec<[u8; 3]>, String> {
        let raw = self.take(count * 3)?;
        Ok(raw.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
    }

    pub fn skip_subblocks(&mut self) -> Result<(), String> {
        loop {
            let n = self.u8()? as usize;
            if n == 0 {
                return Ok(());
            }
            self.take(n)?;
        }
    }
}

pub fn read_subblocks(r: &mut Reader<'_>) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let n = r.u8()? as usize;
        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(r.take(n)?);
    }
}
