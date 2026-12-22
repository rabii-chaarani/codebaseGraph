use super::*;

mod advance;
impl ByteSource for Decoded<'_> {
    fn artifact_version(&self) -> u64 {
        3
    }
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        let len = out.len().min(self.len.saturating_sub(at) as usize);
        let mut done = 0;
        while done < len {
            done += self.copy_page(at + done as u64, &mut out[done..len])?;
        }
        Ok(done)
    }
}
mod copy;
