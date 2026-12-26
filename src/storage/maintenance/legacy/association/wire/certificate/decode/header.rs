use super::{LegacyIssue, LEGACY_CERTIFICATE_BYTES};
use crate::storage::maintenance::legacy::association::wire::integrity::valid_checksum;

pub(super) fn verify(bytes: &[u8; LEGACY_CERTIFICATE_BYTES]) -> Result<(), LegacyIssue> {
    if &bytes[..8] != b"CGLGCF01"
        || bytes[8] > 1
        || bytes[9..16].iter().any(|b| *b != 0)
        || bytes[648..736].iter().any(|b| *b != 0)
        || !valid_checksum(bytes)
    {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
