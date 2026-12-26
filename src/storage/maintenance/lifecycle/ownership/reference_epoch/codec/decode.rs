use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};

use super::super::super::{invalid, ReferenceEpochRecord, REFERENCE_EPOCH_SIZE};

mod framing;

pub(super) fn record(
    path: &Path,
    identity: FileIdentity,
    bytes: &[u8; REFERENCE_EPOCH_SIZE],
) -> Result<ReferenceEpochRecord, NativeError> {
    let length = framing::payload_length(bytes)?;
    if !framing::valid_header(bytes, length)
        || !checksum_matches(bytes)
        || path_identity(path)? != identity
    {
        return Err(invalid("reference_epoch_record_invalid"));
    }
    let record: ReferenceEpochRecord = serde_json::from_slice(&bytes[12..12 + length])?;
    if record.version != 2 {
        return Err(invalid("reference_epoch_version_unknown"));
    }
    Ok(record)
}

fn checksum_matches(bytes: &[u8; REFERENCE_EPOCH_SIZE]) -> bool {
    Sha256::digest(&bytes[..REFERENCE_EPOCH_SIZE - 32]).as_slice()
        == &bytes[REFERENCE_EPOCH_SIZE - 32..]
}
