use super::ManagedWriteSession;
use crate::error::NativeError;
use crate::storage::run_workspace::{ParentRunScope, RunWorkspace};
use std::path::PathBuf;

impl ManagedWriteSession {
    pub(crate) fn phase_workspace_root(&self) -> PathBuf {
        self.store.layout.phase_workspace_root()
    }
    pub(crate) fn staging_root(&self) -> Option<PathBuf> {
        self.workspace.as_ref().map(RunWorkspace::staging_root)
    }

    pub(crate) fn candidate_db_path(&self) -> PathBuf {
        self.candidate.paths.db_path()
    }

    pub(crate) fn candidate_manifest_path(&self) -> PathBuf {
        self.candidate.paths.manifest_path()
    }

    pub(crate) fn base_manifest_path(&self) -> Result<Option<PathBuf>, NativeError> {
        self.base_generation
            .as_ref()
            .map(|generation| {
                self.store
                    .layout
                    .generation(&generation.generation_id)
                    .map(|paths| paths.manifest_path())
            })
            .transpose()
    }

    pub(crate) fn phase_owner_scope(&self) -> Option<ParentRunScope> {
        self.workspace.as_ref()?.phase_owner_scope()
    }
}
