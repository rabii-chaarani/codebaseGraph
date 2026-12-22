use super::*;
impl Decoded<'_> {
    pub(super) fn copy_page(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        if (self.cancel)() {
            return Err(ValidationIssue::Cancelled);
        }
        let mut cursor = self.source.cursor.borrow_mut();
        if at < cursor.start {
            cursor.stream = input::open(self.source.physical, self.cancel)?;
            cursor.start = 0;
            cursor.end = 0;
        }
        while at >= cursor.end {
            if !cursor.advance(self.cancel)? {
                return Err(ValidationIssue::InvalidSpan);
            }
        }
        let start = (at - cursor.start) as usize;
        let n = out.len().min((cursor.end - at) as usize);
        out[..n].copy_from_slice(&cursor.page.as_slice()[start..start + n]);
        Ok(n)
    }
}
