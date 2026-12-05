use crate::error::NativeError;
use crate::storage::atomic::write_json_atomically;
use crate::storage::run_workspace::RunWorkspace;
use serde::Serialize;
use std::path::Path;

impl RunWorkspace {
    pub(in crate::storage::run_workspace) fn write_metadata(
        &self,
        path: &Path,
        value: &impl Serialize,
    ) -> Result<(), NativeError> {
        if let (Some(registration), Some(owner), Some(mutation)) = (
            &self.workspace_registration,
            self.lease.as_deref(),
            self._reference_mutation.as_ref(),
        ) {
            let publication = crate::process_lifecycle::write_private_json_recorded(path, value)
                .map_err(NativeError::InvalidInput)?;
            if let Some(publication) = publication {
                let _ = registration.record_metadata(owner, mutation, &publication);
            }
            crate::storage::atomic::sync_dir(&self.root)
        } else {
            write_json_atomically(path, value)
        }
    }
}
