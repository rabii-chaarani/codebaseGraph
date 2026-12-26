use super::super::super::Plan;
use crate::storage::locks::created_file_nonce;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;
use std::fs::File;

impl Plan<'_> {
    pub(in crate::storage::maintenance::collection::candidate::advance::leaf::effect) fn check_payload(
        &self,
        file: &File,
    ) -> Result<(), FixedControlError> {
        self.stamp.recheck(file)?;
        if created_file_nonce(file)? != self.payload_nonce {
            return Err(invalid());
        }
        Ok(())
    }
}
