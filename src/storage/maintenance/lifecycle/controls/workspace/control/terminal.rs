use super::{WorkspaceControl, WorkspaceDisposition, WorkspacePhase};

impl WorkspaceControl {
    pub(in crate::storage::maintenance::lifecycle::controls) fn is_terminal_complete(
        &self,
    ) -> bool {
        matches!(
            self.phase,
            WorkspacePhase::Quiescent | WorkspacePhase::Retiring
        ) && self.disposition != WorkspaceDisposition::None
            && self.registered == self.closed
            && self.source_epoch == self.sealed_source
    }
}
