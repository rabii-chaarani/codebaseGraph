use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct RunWorkspace {
    pub(super) path: PathBuf,
    pub(super) defer_disposal: bool,
}

impl RunWorkspace {
    pub(super) fn new(path: PathBuf) -> Self {
        // This predicate only restricts cleanup; it grants no Origin or
        // authority over this directory or any injected child.
        let defer_disposal = crate::db_writer::phase_has_parent_workspace()
            || crate::storage::maintenance::lifecycle::controls::workspace_retention_required(
                &path,
            );
        Self {
            path,
            defer_disposal,
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for RunWorkspace {
    fn drop(&mut self) {
        if self.defer_disposal {
            // Genuine directory/leaf receipts let the bounded terminal lane
            // dispose owned entries. Recursive Drop cannot infer child Origin.
            return;
        }
        if self.path.is_dir() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
