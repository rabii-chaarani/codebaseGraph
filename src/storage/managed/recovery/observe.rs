mod references;

use crate::error::NativeError;
use crate::storage::managed::ManagedStore;
use std::fs;

impl ManagedStore {
    /// Committed readers resolve only required transactions. Optional generation
    /// metadata and janitor traversal never gate opening an existing graph.
    pub(super) fn has_existing_run_work(&self) -> Result<bool, NativeError> {
        match fs::symlink_metadata(self.layout.runs_root()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
            Ok(_) => self.has_reference_run_work(),
        }
    }
}
