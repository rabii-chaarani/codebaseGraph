mod bytes;

use super::super::super::{files::stable::stamp, OriginFacts, PAYLOAD_NAME};
use crate::error::NativeError;
use {
    crate::storage::locks::created_file_nonce, crate::storage::locks::FixedFileStamp,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn read(
    facts: &OriginFacts,
    directory: &RootedDirectory,
) -> Result<FixedFileStamp, NativeError> {
    let payload = directory.open_readonly_file(PAYLOAD_NAME)?;
    let before = stamp(&payload)?;
    if created_file_nonce(&payload)? != Some(facts.payload_nonce) {
        return Err(NativeError::InvalidInput(
            "artifact_origin_publication_nonce_changed".into(),
        ));
    }
    if facts.payload_stamp != Some(before) {
        bytes::verify(facts, before, &payload)?;
    }
    Ok(before)
}
