use super::*;
impl Cursor<'_> {
    pub(in crate::storage::maintenance::legacy::association::cache::decoded) fn advance(
        &mut self,
        cancel: &dyn Fn() -> bool,
    ) -> Result<bool, ValidationIssue> {
        if cancel() {
            return Err(ValidationIssue::Cancelled);
        }
        let n = self
            .stream
            .read(self.page.as_mut_slice())
            .map_err(input::issue)?;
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
