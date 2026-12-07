use super::{boxed, BoundJob};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::{
    prepare_scoped_invalidation, PreparedScopedInvalidation,
};

pub(super) fn prepare(
    bound: &BoundJob<'_, '_>,
) -> Result<Option<MemoryBox<PreparedScopedInvalidation>>, FixedControlError> {
    if bound.job.mode.is_direct() {
        return Ok(None);
    }
    let memory = bound.preparation.memory;
    let prepared = prepare_scoped_invalidation(bound.preparation.domain, memory)?;
    boxed(prepared, memory).map(Some)
}
