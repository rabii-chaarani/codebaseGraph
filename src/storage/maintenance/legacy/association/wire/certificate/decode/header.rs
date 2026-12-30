use super::{LegacyIssue, LEGACY_CERTIFICATE_BYTES};
use crate::storage::maintenance::legacy::association::wire::integrity::valid_checksum;

pub(super) fn verify(bytes: &[u8; LEGACY_CERTIFICATE_BYTES]) -> Result<Option<u64>, LegacyIssue> {
    if bytes[8] > 1
        || bytes[9..16].iter().any(|b| *b != 0)
        || bytes[656..736].iter().any(|b| *b != 0)
        || !valid_checksum(bytes)
    {
        return Err(LegacyIssue::Unknown);
    }
    let len = super::get_u64(&bytes[648..]);
    match &bytes[..8] {
        b"CGLGCF01" if len == 0 => Ok(None),
        b"CGLGCF02" if (1..=isize::MAX as u64).contains(&len) => Ok(Some(len)),
        _ => Err(LegacyIssue::Unknown),
    }
}
