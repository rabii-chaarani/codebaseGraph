use super::super::{invalid, Job};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::guard::checked;
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;

mod encode;
pub(super) mod header;
mod source;

pub(in super::super) use encode::native_payload;

pub(super) const BYTES: usize = 3968;
const MAGIC: &[u8; 8] = b"CGLGNCP1";

pub(in super::super) fn validate_native_payload(
    bytes: &[u8],
    job: &Job,
    version: LegacyClosedVersion,
    original: &LegacyStreamHeader,
) -> Result<(), FixedControlError> {
    if !has_format(bytes)
        || bytes[2568] != job.mode as u8
        || bytes[2569] != job.member_len
        || bytes[2576..2704] != job.member_name
        || !checked(bytes)
    {
        return Err(invalid());
    }
    source::verify(bytes, version, original)
}

fn has_format(bytes: &[u8]) -> bool {
    bytes.len() == BYTES && bytes.starts_with(MAGIC)
}
