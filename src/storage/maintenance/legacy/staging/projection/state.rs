mod begin;
mod restore;

use super::super::StagingIssue;
use super::{StagingProjection, StagingProjectionCheckpoint};

impl StagingProjection {
    pub(crate) fn checkpoint(&self) -> StagingProjectionCheckpoint {
        self.committed
    }
    pub(crate) fn acknowledge(&mut self, published_digest: [u8; 32]) -> Result<(), StagingIssue> {
        let cp = self.pending.ok_or(StagingIssue::Unknown)?;
        if cp.digest() != published_digest {
            return Err(StagingIssue::Changed);
        }
        self.committed = cp;
        self.pending = None;
        Ok(())
    }
}
