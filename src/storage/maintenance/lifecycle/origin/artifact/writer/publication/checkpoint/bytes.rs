use super::super::super::super::files::{hash::hash_payload, recheck::recheck};
use super::super::super::super::OriginFacts;
use super::FixedFileStamp;
use crate::error::NativeError;
use std::fs::File;

pub(super) fn verify(
    facts: &OriginFacts,
    before: FixedFileStamp,
    payload: &File,
) -> Result<(), NativeError> {
    let actual = hash_payload(payload)?;
    recheck(before, payload)?;
    if actual != (facts.byte_len, facts.payload_sha256) {
        return Err(NativeError::InvalidInput(
            "artifact_origin_publication_bytes_changed".into(),
        ));
    }
    Ok(())
}
