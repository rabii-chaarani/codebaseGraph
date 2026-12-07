mod refill;

use super::super::super::StagingIssue;
use super::Csv;

impl Csv<'_> {
    pub(super) fn byte(&mut self) -> Result<Option<u8>, StagingIssue> {
        if self.cursor == self.filled && !self.refill()? {
            return Ok(None);
        }
        let byte = self.bytes[self.cursor];
        self.cursor += 1;
        self.offset = self.offset.checked_add(1).ok_or(StagingIssue::Unknown)?;
        Ok(Some(byte))
    }
}
