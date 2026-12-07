use super::super::super::super::super::super::{staging, stream, CleanupMemory, FixedControlError};
use super::{ActiveSlot, LegacyClosedVersion};

pub(super) fn read(
    slot: &ActiveSlot,
    original: &LegacyClosedVersion,
    memory: &CleanupMemory,
) -> Result<Option<staging::StagingAssociation>, FixedControlError> {
    let replay = stream::LegacyStreamReplay::new(
        &slot.bound.metadata,
        original,
        original.context_digest(),
        memory,
    )?;
    replay.staging_seal()
}
