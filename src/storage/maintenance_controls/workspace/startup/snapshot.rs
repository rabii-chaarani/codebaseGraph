use super::{FileIdentity, WorkspaceBinding, WorkspaceStartupBinding};
use crate::storage::maintenance_ownership::ReferenceDomain;
use std::path::Path;

impl WorkspaceStartupBinding {
    pub(in crate::storage::maintenance_controls) fn new(
        root: &Path,
        domain: &ReferenceDomain,
        scope: WorkspaceBinding,
        scope_file: FileIdentity,
    ) -> Self {
        Self {
            root: root.to_owned(),
            gate: domain.workspace_startup_path(),
            scope,
            scope_file,
        }
    }
}
