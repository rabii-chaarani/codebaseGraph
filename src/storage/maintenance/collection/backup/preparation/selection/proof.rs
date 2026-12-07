use crate::storage::maintenance::collection::backup::{
    BackupPreparationState, MemoryBox, PreparedCanonical, PreparedPrivateMetadata,
};

use super::{Outcome, Request};

mod address;
mod advance;
mod finish;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Outcome {
    let Some((root, address)) = address::select(request, state, &ready, &metadata)? else {
        return Ok(None);
    };
    // Release the prepared control images before starting native association.
    drop(metadata);
    drop(ready);
    let progress = advance::prepare(request, state, root, address)?;
    finish::prepare(request, state, address, progress)
}
