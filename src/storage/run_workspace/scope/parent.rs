use crate::storage::locks::RunLease;
/// Retains the real parent owner lease through phase creation/execution. This
/// cannot be fabricated from an addressed run directory or serialized facts.
#[derive(Debug)]
pub(crate) struct ParentRunScope {
    owner: std::sync::Arc<RunLease>,
    registration:
        std::sync::Arc<crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration>,
}
impl ParentRunScope {
    pub(in crate::storage) fn owner(&self) -> &RunLease {
        &self.owner
    }
    pub(in crate::storage) fn registration(
        &self,
    ) -> &crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration {
        &self.registration
    }
}
