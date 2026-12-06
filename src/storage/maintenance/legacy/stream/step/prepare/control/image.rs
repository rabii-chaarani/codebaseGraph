use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_metadata_control,
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::stream::step::prepare) fn box_control(
    scope: &RootOriginBinding,
    before: CommitFact,
    payload: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let control = prepare_metadata_control(scope, before, payload, memory)?;
    MemoryBox::new(control, memory).map_err(FixedControlError::Resource)
}
