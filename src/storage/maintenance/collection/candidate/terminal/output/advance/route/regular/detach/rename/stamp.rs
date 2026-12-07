mod changed;
use super::super::{created_file_nonce, FixedControlKind, FixedFileStamp};
use super::{Apply, FixedControlError};
use std::fs::File;

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance::route::regular) fn verify_file(
        &self,
        file: &File,
    ) -> Result<(), FixedControlError> {
        self.work
            .payload
            .stamp
            .ok_or_else(Self::invalid)?
            .recheck(file)?;
        if created_file_nonce(file)? != Some(self.work.origin.binding.operation) {
            return Err(Self::invalid());
        }
        Ok(())
    }
}
