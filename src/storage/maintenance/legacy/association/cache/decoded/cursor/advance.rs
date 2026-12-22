use super::*;
impl Cursor<'_> {
    pub(in crate::storage::maintenance::legacy::association::cache::decoded) fn advance(
        &mut self,
        cancel: &dyn Fn() -> bool,
    ) -> Result<bool, ValidationIssue> {
        if cancel() {
            return Err(ValidationIssue::Schema);
        }
        let n = self
            .stream
            .read(self.page.as_mut_slice())
            .map_err(|_| ValidationIssue::Schema)?;
        if n == 0 {
            return Ok(false);
        }
        self.start = self.end;
        self.end = self
            .start
            .checked_add(n as u64)
            .ok_or(ValidationIssue::Overflow)?;
        Ok(true)
    }
}

impl Cursor<'_> {
    pub(in crate::storage::maintenance::legacy::association::cache::decoded) fn verify(
        &mut self,
        len: u64,
        cancel: &dyn Fn() -> bool,
    ) -> Result<(), ValidationIssue> {
        while self.advance(cancel)? {}
        if self.end != len {
            return Err(ValidationIssue::Schema);
        }
        Ok(())
    }
}
