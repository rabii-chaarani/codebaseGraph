use super::super::super::super::super::locks::{created_file_nonce, RootedDirectory};
use super::super::super::files::{named::receipt_identity, recheck::recheck};
use super::RestorationProof;
use crate::error::NativeError;
use std::fs::File;

impl RestorationProof {
    pub(in crate::storage::maintenance_origin::artifact::restore) fn is_current(
        &self,
        file: &File,
        directory: &RootedDirectory,
    ) -> Result<bool, NativeError> {
        recheck(self.receipt, file)?;
        Ok(receipt_identity(directory)? == self.receipt.identity()
            && created_file_nonce(file)? == Some(self.nonce))
    }
}
