use super::{CleanupMemory, FixedControlError, PreparedAppend};
use crate::storage::maintenance::legacy::stream::LegacyFrameKind;
use crate::storage::maintenance::legacy::stream::LegacyStreamAction;
use crate::storage::maintenance::legacy::stream::LegacyStreamFrame;

pub(super) fn build(
    append: &PreparedAppend<'_>,
    pending: bool,
    memory: &CleanupMemory,
) -> Result<LegacyStreamAction, FixedControlError> {
    let original = &append.original;
    let frame = LegacyStreamFrame::new(
        LegacyFrameKind::NativeCohort,
        original.context_digest(),
        original.sequence(),
        original.chain_digest(),
        append.payload.as_slice(),
        memory,
    )?;
    let action = if pending {
        LegacyStreamAction::FinishAppend(frame)
    } else {
        LegacyStreamAction::BeginAppend(frame)
    };
    Ok(action)
}
