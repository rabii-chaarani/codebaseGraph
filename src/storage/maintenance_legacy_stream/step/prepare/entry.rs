use super::{assemble::assemble, control::Input};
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
    assemble(Input::check(metadata, scope, memory)?, action)
}
