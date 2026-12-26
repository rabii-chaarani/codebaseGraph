mod gate;
mod source;
mod staging;

pub(crate) use source::with_closed_source;
pub(crate) use staging::with_closed_staging_source;

use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::budget::{CleanupMemory, MemoryReservation, MutationGrant},
};

fn reserve(
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, FixedControlError> {
    grant.check()?;
    memory.reserve(24576).map_err(FixedControlError::Resource)
}
