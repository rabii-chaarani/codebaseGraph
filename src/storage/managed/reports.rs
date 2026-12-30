#[cfg(test)]
mod generation;
#[cfg(test)]
mod merge;
mod reconciliation;
mod stage;

#[cfg(test)]
mod tests;

pub(super) use self::reconciliation::{ManagedReconciliation, ManagedRecoveryReport};
pub(super) use self::stage::ManagedJanitorStage;

use crate::error::NativeError;
use crate::storage::run_workspace::RunWorkspaceRecovery;

#[derive(Debug, Clone, Default)]
pub(crate) struct ManagedCleanupReport {
    pub run_recovery: RunWorkspaceRecovery,
    #[cfg(test)]
    pub retired_deleted: usize,
    #[cfg(test)]
    pub retired_pending: usize,
    #[cfg(test)]
    pub retired_generations_deleted: usize,
    #[cfg(test)]
    pub retired_generations_pending: usize,
}

#[derive(Debug)]
pub(crate) struct ManagedJanitorIssue {
    pub stage: ManagedJanitorStage,
    pub source: NativeError,
}
#[derive(Debug, Default)]
pub(crate) struct ManagedJanitorReport {
    pub legacy: ManagedCleanupReport,
    pub pending: bool,
    pub observation_complete: bool,
    pub issue_count: usize,
    pub first_issue: Option<ManagedJanitorIssue>,
    pub deferred_reason: Option<&'static str>,
}
impl ManagedJanitorReport {
    #[cfg(test)]
    pub(super) fn complete() -> Self {
        // A complete pass can replace the pending status from an older pass.
        Self {
            observation_complete: true,
            ..Self::default()
        }
    }
    pub(super) fn issue(&mut self, stage: ManagedJanitorStage, source: NativeError, pending: bool) {
        self.issue_count = self.issue_count.saturating_add(1);
        // Keep the first failure as the most actionable physical cause.
        if self.first_issue.is_none() {
            self.first_issue = Some(ManagedJanitorIssue { stage, source });
        }
        self.pending |= pending;
    }
}

#[cfg(test)]
#[derive(Debug)]
pub(crate) struct ManagedPublication {
    pub generation_id: String,
    pub janitor: ManagedJanitorReport,
}
