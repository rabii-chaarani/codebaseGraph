use super::{NativeError, RootedDirectory};
use crate::storage::locks::created_file_nonce;
use crate::storage::maintenance::lifecycle::controls::WorkspaceBinding;

pub(super) fn open(
    directory: &RootedDirectory,
    scope: &WorkspaceBinding,
) -> Result<Option<RootedDirectory>, NativeError> {
    let origins = directory.open_directory(b".workspace-origins")?;
    if origins.identity() != scope.origins
        || created_file_nonce(&origins.pin_handle()?)? != Some(scope.origins_nonce)
    {
        return Ok(None);
    }
    Ok(Some(origins))
}
