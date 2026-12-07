use super::super::{invalid, Control, Job};
use super::prefix;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod verify;

const FRAME_BYTES: usize = 4096;

/// Replay the single committed custody frame at the recorded tail boundary.
/// Any additional bytes leave the source blocked for recovery.
#[inline(never)]
pub(in super::super) fn read_custody(
    metadata: &PreparedPrivateMetadata,
    control: &Control,
    job: &Job,
    memory: &CleanupMemory,
) -> Result<LegacyStreamHeader, FixedControlError> {
    if metadata.stream_len()
        != control
            .offset
            .checked_add(FRAME_BYTES as u64)
            .ok_or_else(invalid)?
    {
        return Err(invalid());
    }
    let mut bytes = memory
        .reserve(FRAME_BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(FRAME_BYTES)
        .map_err(FixedControlError::Resource)?;
    metadata.read_stream_exact(control.offset, bytes.as_mut_slice())?;
    let original = verify::frame(bytes.as_slice(), control, job)?;
    prefix::committed(metadata, original, memory)?;
    Ok(original)
}
