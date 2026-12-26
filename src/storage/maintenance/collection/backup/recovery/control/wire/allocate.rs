use crate::storage::maintenance::collection::backup::{
    CleanupMemory, FixedControlError, MemoryBox, RestoreControl,
};

#[inline(never)]
pub(in crate::storage::maintenance::collection::backup) fn boxed_restore_control(
    payload: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<RestoreControl>, FixedControlError> {
    let control = RestoreControl::decode(payload)?;
    MemoryBox::new(control, memory).map_err(FixedControlError::Resource)
}
