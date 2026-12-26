use crate::storage::maintenance::collection::backup::{
    changed, BackupAddress, BackupPreparationState, FixedControlError, PreparedCanonical,
    PreparedPrivateMetadata, RootedDirectory,
};

use super::Request;

mod cursor;
mod discover;

#[inline(never)]
pub(super) fn select(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    ready: &PreparedCanonical,
    metadata: &PreparedPrivateMetadata,
) -> Result<Option<(RootedDirectory, BackupAddress)>, FixedControlError> {
    let payload = metadata.payload().ok_or_else(changed)?;
    let scope = ready.origin_scope();
    let Some(cursor) = cursor::read(payload, scope)? else {
        return Ok(None);
    };
    let root = RootedDirectory::open_readonly_root(request.domain.artifact_root(), scope.root)?;
    let address = discover::select(request, state, &root, &cursor)?;
    Ok(address.map(|address| (root, address)))
}
