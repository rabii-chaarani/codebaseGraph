use super::super::Problem;
use super::Error;
use crate::storage::locks::created_file_nonce;
use std::fs::File;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn verify_birth(
    file: &File,
    operation: [u8; 32],
) -> Result<(), Error> {
    if created_file_nonce(file)? != Some(operation) {
        return Err(Problem::Changed.into());
    }
    Ok(())
}
