use crate::error::NativeError;
use crate::storage::managed::ManagedStore;
use crate::storage::run_workspace::RunWorkspace;
use std::fs;

impl ManagedStore {
    pub(in crate::storage::managed) fn has_reference_run_work(&self) -> Result<bool, NativeError> {
        for entry in fs::read_dir(self.layout.runs_root())? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && entry.file_name().to_string_lossy().starts_with("run-")
                && RunWorkspace::reference_domain(&entry.path())?.is_some()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
