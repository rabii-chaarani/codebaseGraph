use super::{RootedDirectory, WorkspaceCreatedDirectory, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::process_lifecycle::FreshLifecycleDirectory;
use crate::storage::locks::path_identity;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

impl WorkspaceCreatedDirectory {
    pub(crate) fn from_lifecycle(
        fresh: &FreshLifecycleDirectory,
    ) -> Result<Option<Self>, NativeError> {
        let path = fresh.path();
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return Ok(None);
        };
        if !name.is_ascii() || name.len() > 255 {
            return Ok(None);
        }
        let parent_path = path.parent().ok_or_else(invalid_control_io)?;
        let parent_id = path_identity(parent_path)?;
        let parent = RootedDirectory::open(parent_path, parent_id)?;
        let directory = parent.open_directory(name.as_bytes())?;
        if directory.identity() != fresh.directory().identity() {
            return Err(invalid_control_io().into());
        }
        Self::record(scope, parent, directory, name.as_bytes())
    }
}
