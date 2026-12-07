use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::protocol::header::wire::read;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

pub(super) fn read<'a>(
    metadata: &'a PreparedPrivateMetadata,
    expected: impl FnOnce() -> [u8; 32],
    context: [u8; 32],
    require_backup: bool,
    memory: &'a CleanupMemory,
) -> Result<LegacyStreamReplay<'a>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<LegacyStreamReplay<'_>>() + 8192)
        .map_err(FixedControlError::Resource)?;
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let state = read::state(metadata.payload().ok_or_else(invalid)?)?;
    if (require_backup && !state.identity.is_backup())
        || state.identity.source.digest() != expected()
        || state.identity.context != context
        || metadata.stream_len() < state.extent.committed.offset
    {
        return Err(invalid());
    }
    Ok(LegacyStreamReplay {
        metadata,
        state,
        memory,
        _floor: floor,
    })
}
