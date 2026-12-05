mod bytes;

use super::super::super::super::super::locks::{file_identity, FixedFileStamp, RootedDirectory};
use super::super::super::{files::named::payload_identity, OriginFacts};
use crate::error::NativeError;
use std::fs::File;

pub(super) fn written(
    facts: &OriginFacts,
    directory: &RootedDirectory,
    payload: &File,
    expected: (u64, [u8; 32]),
) -> Result<FixedFileStamp, NativeError> {
    let (before, actual) = bytes::read(payload, facts.payload_nonce)?;
    if directory.identity() != facts.directory
        || payload_identity(directory)? != facts.payload
        || file_identity(payload)? != facts.payload
        || actual != expected
    {
        return Err(NativeError::InvalidInput(
            "artifact_origin_written_bytes_differ".into(),
        ));
    }
    Ok(before)
}
