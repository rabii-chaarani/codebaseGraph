use super::{Apply, FixedControlError};
use crate::storage::locks::{created_file_nonce, RootedDirectory};
use std::fs::File;

impl Apply<'_> {
    pub(super) fn verify_directory(
        &self,
        directory: &RootedDirectory,
    ) -> Result<File, FixedControlError> {
        let binding = self.work.origin.binding;
        if directory.identity() != binding.output {
            return Err(Self::invalid());
        }
        let file = directory.pin_handle()?;
        self.work
            .payload
            .stamp
            .ok_or_else(Self::invalid)?
            .recheck(&file)?;
        if created_file_nonce(&file)? != Some(binding.operation) {
            return Err(Self::invalid());
        }
        Ok(file)
    }
}
