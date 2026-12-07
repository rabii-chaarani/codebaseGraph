use crate::storage::maintenance::collection::backup::{
    BackupPreparationState, MemoryBox, PreparedCanonical, PreparedPrivateMetadata,
};

use super::{Outcome, Request};

mod certified;
mod proof;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Outcome {
    if state.certified.is_none() {
        return proof::prepare(request, state, ready, metadata);
    }
    certified::prepare(request, state, ready, metadata)
}
