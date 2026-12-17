use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn phase_owner_scope(
        &self,
    ) -> Option<crate::storage::run_workspace::ParentRunScope> {
        match self {
            Self::Direct { workspace, .. } => workspace.phase_owner_scope(),
            Self::Managed { session, .. } => session.phase_owner_scope(),
        }
    }

    pub(in crate::api::materialization) fn phase_workspace_root(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.phase_workspace_root(),
            Self::Managed { session, .. } => session.phase_workspace_root(),
        }
    }
}
