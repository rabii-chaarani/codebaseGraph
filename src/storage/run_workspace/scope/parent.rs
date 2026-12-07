use crate::storage::locks::RunLease;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use crate::storage::run_workspace::RunWorkspace;

/// Retains the real parent owner lease through phase creation/execution. This
/// cannot be fabricated from an addressed run directory or serialized facts.
#[derive(Debug)]
pub(crate) struct ParentRunScope {
    owner: std::sync::Arc<RunLease>,
    registration:
        std::sync::Arc<crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration>,
}
impl ParentRunScope {
    pub(crate) fn retain(&self) -> Self {
        // The child phase must outlive any local handle used to launch it.
        Self {
            owner: std::sync::Arc::clone(&self.owner),
            registration: std::sync::Arc::clone(&self.registration),
        }
    }
    pub(crate) fn domain(&self) -> &ReferenceDomain {
        self.registration.domain()
    }
    pub(in crate::storage) fn owner(&self) -> &RunLease {
        &self.owner
    }
    pub(in crate::storage) fn registration(
        &self,
    ) -> &crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration {
        &self.registration
    }
}

impl RunWorkspace {
    pub(crate) fn phase_owner_scope(&self) -> Option<ParentRunScope> {
        Some(ParentRunScope {
            owner: std::sync::Arc::clone(self.lease.as_ref()?),
            registration: std::sync::Arc::clone(self.workspace_registration.as_ref()?),
        })
    }
}
