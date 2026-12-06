use super::{box_step, control::Input, plan};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::stream::step::action::LegacyStreamAction,
    crate::storage::maintenance::legacy::stream::step::owned::PreparedLegacyStreamStep,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

#[inline(never)]
pub(in crate::storage) fn prepare_stream_step_from_metadata(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: &RootOriginBinding,
    action: LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStreamStep>, FixedControlError> {
    let input = Input::check(metadata, scope, memory)?;
    let mut header = input.read_or_start(action.initial())?;
    let plan = plan::for_action(&mut header.state, &input.metadata, action, input.memory)?;
    box_step::finish(input, header, plan)
}
