use crate::storage::maintenance::collection::backup::{
    changed, control_work, BackupPreparationState, MemoryBox, PreparedCanonical,
    PreparedPrivateMetadata,
};

use super::{Outcome, Request};

mod cursor;
mod intent;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Outcome {
    let payload = metadata.payload().ok_or_else(changed)?;
    let backup = state.certified.take().ok_or_else(changed)?;
    let scope = ready.origin_scope();
    if backup.association.source_epoch() != request.expected || backup.plan.root != scope.root {
        return Err(changed());
    }
    let (cursor, prefix) = cursor::resume(request, &metadata, payload, scope)?;
    let control = intent::create(&backup, cursor, prefix, request.expected.counter())?;
    control_work(metadata, &control.encode(), request.memory, request.cancel).map(Some)
}
