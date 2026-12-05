use super::{box_step, control::Input, plan};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_stream::step::{
    action::LegacyStreamAction, owned::PreparedLegacyStreamStep,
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
