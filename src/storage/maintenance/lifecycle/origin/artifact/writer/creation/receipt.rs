mod initial;

pub(super) use initial::initialize;

use super::super::super::ORIGIN_NAME;
use crate::error::NativeError;
use std::fs::File;
use {
    crate::storage::locks::created_file_nonce, crate::storage::locks::file_identity,
    crate::storage::locks::set_created_file_nonce, crate::storage::locks::FileIdentity,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn create(
    directory: &RootedDirectory,
    nonce: [u8; 32],
) -> Result<(File, FileIdentity, bool), NativeError> {
    let file = directory.create_new(ORIGIN_NAME)?;
    // Only the exclusive creator may bind receipt birth to the operation.
    let stamped = set_created_file_nonce(&file, &nonce).is_ok()
        && created_file_nonce(&file).ok().flatten() == Some(nonce);
    let identity = file_identity(&file)?;
    Ok((file, identity, stamped))
}
