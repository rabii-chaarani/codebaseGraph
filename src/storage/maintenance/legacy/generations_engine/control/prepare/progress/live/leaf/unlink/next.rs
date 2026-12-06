use super::BoundJob;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::generations_engine::{
    control::Control, control_update, INSPECT,
};
use crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate;

pub(super) fn update(
    bound: &BoundJob<'_, '_>,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let mut next = Control::decode(&bound.verified.control.encode())?;
    next.stage = INSPECT;
    next.index += 1;
    next.stamp = None;
    next.digest = [0; 32];
    control_update(&bound.metadata, &next, bound.preparation.memory)
}
