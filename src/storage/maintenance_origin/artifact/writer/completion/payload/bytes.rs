use super::super::super::super::super::super::locks::{created_file_nonce, FixedFileStamp};
use super::super::super::super::files::{hash::hash_payload_checkpoint, recheck::recheck};
use crate::error::NativeError;
use std::fs::File;

type Bytes = (u64, [u8; 32]);

pub(super) fn read(
    payload: &File,
    nonce: [u8; 32],
) -> Result<(FixedFileStamp, Bytes), NativeError> {
    let (before, actual) = hash_payload_checkpoint(payload, &|| false)?;
    recheck(before, payload)?;
    if created_file_nonce(payload)? != Some(nonce) {
        return Err(NativeError::InvalidInput(
            "artifact_origin_payload_nonce_changed".into(),
        ));
    }
    Ok((before, actual))
}
