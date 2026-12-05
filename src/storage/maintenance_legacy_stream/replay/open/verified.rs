use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;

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
    let header = LegacyStreamHeader::decode(metadata.payload().ok_or_else(invalid)?)?;
    if (require_backup && !header.identity.is_backup())
        || header.identity.source.digest() != expected()
        || header.identity.context != context
        || metadata.stream_len() < header.extent.committed.offset
    {
        return Err(invalid());
    }
    Ok(LegacyStreamReplay {
        metadata,
        header,
        memory,
        _floor: floor,
    })
}
