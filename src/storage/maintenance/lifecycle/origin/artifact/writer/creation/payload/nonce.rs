mod random;
pub(super) use random::generate;

use super::super::super::super::PAYLOAD_NAME;
use crate::error::NativeError;
use std::fs::File;
use {
    crate::storage::locks::created_file_nonce, crate::storage::locks::set_created_file_nonce,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};

pub(super) fn bind(
    directory: &RootedDirectory,
    payload: &File,
    before: FixedFileStamp,
    created: bool,
    operation_nonce: [u8; 32],
) -> Result<[u8; 32], NativeError> {
    if let Some(nonce) = created_file_nonce(payload)? {
        return if !created && nonce != [0; 32] {
            Ok(nonce)
        } else {
            Err(NativeError::InvalidInput(
                "artifact_origin_existing_creation_marker".into(),
            ))
        };
    }
    // Byte-equal attestation may add an immutable marker without claiming creation.
    let writable = directory.open_existing(PAYLOAD_NAME)?;
    before.recheck(&writable).map_err(|_| {
        NativeError::InvalidInput("artifact_origin_attestation_source_changed".into())
    })?;
    set_created_file_nonce(&writable, &operation_nonce)?;
    if created_file_nonce(payload)? != Some(operation_nonce) {
        return Err(NativeError::InvalidInput(
            "artifact_origin_marker_readback_changed".into(),
        ));
    }
    Ok(operation_nonce)
}
