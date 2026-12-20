use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::{prepare_metadata_control, PreparedControlUpdate, RootOriginBinding},
            controls::CommitFact,
        },
    },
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
