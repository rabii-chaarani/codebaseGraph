use super::*;
impl ByteSource for Counting {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        let n = self.0.as_slice().read_at(at, out)?;
        self.1.set(self.1.get() + n as u64);
        Ok(n)
    }
}
