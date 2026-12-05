use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{
    prepare_metadata_control, PreparedControlUpdate, RootOriginBinding,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_controls::CommitFact;

#[inline(never)]
pub(in crate::storage::maintenance_legacy_stream::step::prepare) fn box_control(
    scope: &RootOriginBinding,
    before: CommitFact,
    payload: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let control = prepare_metadata_control(scope, before, payload, memory)?;
    MemoryBox::new(control, memory).map_err(FixedControlError::Resource)
}
