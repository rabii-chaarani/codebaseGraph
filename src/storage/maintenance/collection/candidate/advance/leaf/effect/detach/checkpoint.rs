use super::super::super::Plan;
use crate::storage::locks::FixedControlError;
use crate::storage::locks::{created_file_nonce, FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;
use std::fs::File;

impl Plan<'_> {
    pub(super) fn observe_rename(&mut self, moved: &File) -> Result<(), FixedControlError> {
        let current = FixedFileStamp::capture(moved, FixedControlKind::File)?;
        let mut before = [0; 80];
        let mut after = [0; 80];
        self.stamp.encode_checkpoint(&mut before);
        current.encode_checkpoint(&mut after);
        // Only an observed own rename may change ctime; the rest of the proof stays exact.
        if before[..64] != after[..64] || created_file_nonce(moved)? != self.payload_nonce {
            return Err(invalid());
        }
        *self.post_rename = Some(current);
        Ok(())
    }
}
