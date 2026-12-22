use super::*;

mod advance;
impl super::source::ReadAt for Decoded<'_> {
    fn read_logical(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        let mut done = 0;
        while done < out.len() {
            done += self.copy_page(at + done as u64, &mut out[done..])?;
        }
        Ok(done)
    }
}
mod copy;
