mod nonce;

use super::super::super::{files::stable::stamp, PAYLOAD_NAME};
use crate::error::NativeError;
use std::fs::File;
use {
    crate::storage::locks::file_identity, crate::storage::locks::FileIdentity,
    crate::storage::locks::RootedDirectory,
};

pub(super) struct PayloadBirth {
    pub(super) identity: FileIdentity,
    pub(super) operation_nonce: [u8; 32],
    pub(super) payload_nonce: [u8; 32],
}

pub(super) fn bind(
    directory: &RootedDirectory,
    payload: &File,
    created: bool,
) -> Result<PayloadBirth, NativeError> {
    let before = stamp(payload)?;
    let named = directory.open_readonly_file(PAYLOAD_NAME)?;
    if file_identity(&named)? != before.identity() {
        return Err(NativeError::InvalidInput(
            "artifact_origin_payload_changed".into(),
        ));
    }
    if created && before.len() != 0 {
        return Err(NativeError::InvalidInput(
            "artifact_origin_created_payload_not_empty".into(),
        ));
    }
    let operation_nonce = nonce::generate()?;
    let payload_nonce = nonce::bind(directory, payload, before, created, operation_nonce)?;
    Ok(PayloadBirth {
        identity: before.identity(),
        operation_nonce,
        payload_nonce,
    })
}
