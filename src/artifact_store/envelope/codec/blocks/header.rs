use super::*;
impl<R: BufRead> Blocks<R> {
    pub(super) fn next(&mut self) -> io::Result<()> {
        self.input.read_exact(&mut self.header)?;
        self.sent = 0;
        let [a, b, c] = self.header;
        let bits = u32::from_le_bytes([a, b, c, 0]);
        self.last = bits & 1 != 0;
        let body = match (bits >> 1) & 3 {
            0 | 2 => (bits >> 3) as usize,
            1 => 1, // RLE stores one byte, regardless of decoded size.
            _ => return Err(invalid()),
        };
        self.left = body + 4 * usize::from(self.last);
        Ok(())
    }
}
