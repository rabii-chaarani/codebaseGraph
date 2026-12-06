use super::{LegacyIssue, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::wire::integrity::valid_checksum;

pub(super) fn verify(bytes: &[u8; LEGACY_CHECKPOINT_BYTES]) -> Result<(), LegacyIssue> {
    if &bytes[..8] != b"CGLGCP01"
        || bytes[8] > 3
        || bytes[9] > 1
        || bytes[10] > 1
        || bytes[11] > 1
        || bytes[12..16].iter().any(|b| *b != 0)
        || bytes[1153..2016].iter().any(|b| *b != 0)
        || !valid_checksum(bytes)
    {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
