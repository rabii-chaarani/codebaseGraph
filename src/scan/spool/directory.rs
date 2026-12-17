use super::{fs, NativeError, Path};

pub(super) fn create_snapshot_directory(path: &Path) -> Result<(), NativeError> {
    if let Ok(Some(created)) =
        crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory::create_new(
            path,
        )
    {
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(
            &created,
        );
        return Ok(());
    }
    Ok(fs::create_dir_all(path)?)
}
