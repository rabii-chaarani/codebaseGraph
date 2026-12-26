use super::super::super::super::ByteSource;
use super::{Csv, StagingIssue};
use sha2::Digest;

impl Csv<'_> {
    pub(super) fn refill(&mut self) -> Result<bool, StagingIssue> {
        if (self.cancel)() {
            return Err(StagingIssue::Cancelled);
        }
        if self.loaded == self.source.len {
            return Ok(false);
        }
        self.filled = self.source.read_at(self.loaded, &mut self.bytes)?;
        if self.filled == 0 {
            return Err(StagingIssue::Changed);
        }
        self.loaded = self
            .loaded
            .checked_add(self.filled as u64)
            .ok_or(StagingIssue::Unknown)?;
        self.hash.update(&self.bytes[..self.filled]);
        self.cursor = 0;
        Ok(true)
    }
}
