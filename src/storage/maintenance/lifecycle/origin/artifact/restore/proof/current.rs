use super::super::super::files::{named::receipt_identity, recheck::recheck};
use super::RestorationProof;
use crate::error::NativeError;
use std::fs::File;
use {crate::storage::locks::created_file_nonce, crate::storage::locks::RootedDirectory};

impl RestorationProof {
    pub(in crate::storage::maintenance::lifecycle::origin::artifact::restore) fn is_current(
        &self,
        file: &File,
        directory: &RootedDirectory,
    ) -> Result<bool, NativeError> {
        recheck(self.receipt, file)?;
        Ok(receipt_identity(directory)? == self.receipt.identity()
            && created_file_nonce(file)? == Some(self.nonce))
    }
}
