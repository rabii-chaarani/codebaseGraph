use super::super::contents;
use super::{invalid_control_io, NativeError, WorkspaceMetadataCreator};
use crate::storage::locks::{created_file_nonce, FixedControlKind, FixedFileStamp};
use sha2::{Digest, Sha256};
use std::fs::File;

pub(super) fn verify(file: &File, creator: &WorkspaceMetadataCreator) -> Result<(), NativeError> {
    let stamp =
        FixedFileStamp::capture(file, FixedControlKind::File).map_err(|_| invalid_control_io())?;
    if stamp.identity() != creator.identity
        || stamp.len() != creator.len
        || created_file_nonce(file)? != Some(creator.operation)
    {
        return Err(invalid_control_io().into());
    }
    let mut hash = Sha256::new();
    contents::hash(file, creator.len, &mut hash)?;
    stamp.recheck(file).map_err(|_| invalid_control_io())?;
    if <[u8; 32]>::from(hash.finalize()) != creator.digest {
        return Err(invalid_control_io().into());
    }
    Ok(())
}
