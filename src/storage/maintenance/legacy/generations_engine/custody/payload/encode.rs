use super::{FixedControlError, Job, LegacyClosedVersion, LegacyStreamHeader, BYTES, MAGIC};
use crate::storage::maintenance::collection::budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance::legacy::guard::checksum;

#[inline(never)]
pub(in super::super::super) fn native_payload(
    job: &Job,
    version: LegacyClosedVersion,
    original: LegacyStreamHeader,
    memory: &CleanupMemory,
) -> Result<ReservedBytes, FixedControlError> {
    let mut payload = memory
        .reserve(BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(BYTES)
        .map_err(FixedControlError::Resource)?;
    let bytes = payload.as_mut_slice();
    bytes.fill(0);
    bytes[..8].copy_from_slice(MAGIC);
    original.encode((&mut bytes[8..2056]).try_into().unwrap());
    version.encode_checkpoint((&mut bytes[2056..2568]).try_into().unwrap());
    bytes[2568] = job.mode as u8;
    bytes[2569] = job.member_len;
    bytes[2576..2704].copy_from_slice(&job.member_name);
    checksum(bytes);
    Ok(payload)
}
