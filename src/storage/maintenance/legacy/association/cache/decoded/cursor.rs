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
        if (self.cancel)() {
            return Err(ValidationIssue::Schema);
        }
        if at >= self.len {
            return Ok(0);
        }
        let mut cursor = self.cursor.borrow_mut();
        if at < cursor.start {
            cursor.stream = input::open(self.physical, self.cancel)?;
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
