mod stream;

use super::{recheck::recheck, stable::stamp};
use crate::error::NativeError;
use crate::storage::locks::FixedFileStamp;
use std::fs::File;
use stream::digest;

type PayloadBytes = (u64, [u8; 32]);

/// Hash actual stable file bytes. Producer callers are outside janitor budget;
/// observation callers precharge this fixed buffer/state in the shared account.
pub(crate) fn hash_payload(file: &File) -> Result<PayloadBytes, NativeError> {
    hash_payload_checked(file, &|| false)
}

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn hash_payload_checked(
    file: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<PayloadBytes, NativeError> {
    hash_payload_checkpoint(file, cancel).map(|(_, bytes)| bytes)
}

/// Keep the same checkpoint that bounded the hash for the writer's readback.
pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn hash_payload_checkpoint(
    file: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<(FixedFileStamp, PayloadBytes), NativeError> {
    let before = stamp(file)?;
    let (len, digest) = digest(file, cancel)?;
    recheck(before, file)?;
    if len != before.len() {
        return Err(NativeError::InvalidInput(
            "artifact_origin_length_changed".into(),
        ));
    }
    Ok((before, (len, digest)))
}
