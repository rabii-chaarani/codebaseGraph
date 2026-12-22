use super::*;
impl super::super::source::ReadAt for Spool<'_> {
    fn read_logical(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        FileSource {
            file: &self.source,
            len: self.len,
        }
        .read_at(at, out)
    }
}
