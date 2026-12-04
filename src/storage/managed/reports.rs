use crate::error::NativeError;
use crate::storage::run_workspace::RunWorkspaceRecovery;

#[derive(Debug, Clone, Default)]
pub(crate) struct ManagedCleanupReport {
    pub run_recovery: RunWorkspaceRecovery,
    #[cfg(test)]
    pub retired_deleted: usize,
    pub retired_pending: usize,
    #[cfg(test)]
    pub retired_generations_deleted: usize,
    pub retired_generations_pending: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ManagedJanitorStage {
    #[cfg(test)]
    PreviousRetirementMarker,
    PublishedRunJournal,
    TerminalRunRemoval,
    #[cfg(test)]
    GenerationEnumeration,
    #[cfg(test)]
    RetiredGenerationRemoval,
    GenerationDisposition,
}
impl ManagedJanitorStage {
    pub(crate) fn reason(self) -> &'static str {
        match self {
            #[cfg(test)]
            Self::PreviousRetirementMarker => "managed_previous_retirement_pending",
            Self::PublishedRunJournal => "managed_run_journal_pending",
            Self::TerminalRunRemoval => "managed_run_cleanup_pending",
            #[cfg(test)]
            Self::GenerationEnumeration => "managed_generation_observation_pending",
            #[cfg(test)]
            Self::RetiredGenerationRemoval => "managed_generation_cleanup_pending",
            Self::GenerationDisposition => "managed_generation_disposition_pending",
        }
    }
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
    pub(super) fn complete() -> Self {
        Self {
            observation_complete: true,
            ..Self::default()
        }
    }
    pub(super) fn issue(&mut self, stage: ManagedJanitorStage, source: NativeError, pending: bool) {
        self.issue_count = self.issue_count.saturating_add(1);
        if self.first_issue.is_none() {
            self.first_issue = Some(ManagedJanitorIssue { stage, source });
        }
        self.pending |= pending;
    }
    pub(crate) fn record_generation_disposition_failure(&mut self, error: NativeError) {
        #[cfg(test)]
        if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
            eprintln!("generation disposition failed: {error:?}");
        }
        self.issue(ManagedJanitorStage::GenerationDisposition, error, true);
    }

    pub(crate) fn merge_latest(&mut self, mut latest: Self) {
        self.issue_count = self.issue_count.saturating_add(latest.issue_count);
        if self.first_issue.is_none() {
            self.first_issue = latest.first_issue.take();
        }
        if latest.observation_complete {
            self.pending = latest.pending;
            self.legacy = latest.legacy;
        } else {
            self.pending |= latest.pending;
            self.legacy.run_recovery.skipped_locked = self
                .legacy
                .run_recovery
                .skipped_locked
                .max(latest.legacy.run_recovery.skipped_locked);
            self.legacy.retired_pending = self
                .legacy
                .retired_pending
                .max(latest.legacy.retired_pending);
            self.legacy.retired_generations_pending = self.legacy.retired_pending;
        }
        self.observation_complete &= latest.observation_complete;
        self.deferred_reason = latest.deferred_reason.or(self.deferred_reason);
    }
    #[cfg(test)]
    pub(super) fn into_legacy(mut self) -> Result<ManagedCleanupReport, NativeError> {
        match self.first_issue.take() {
            Some(issue) => Err(issue.source),
            None => Ok(self.legacy),
        }
    }
}
#[derive(Debug)]
pub(crate) struct ManagedPublication {
    pub generation_id: String,
    pub janitor: ManagedJanitorReport,
}
#[derive(Debug)]
pub(crate) struct ManagedReconciliation {
    pub recovery: ManagedRecoveryReport,
    pub janitor: ManagedJanitorReport,
}
#[derive(Debug, Default)]
pub(crate) struct ManagedRecoveryReport {
    pub publishing_recovered: usize,
    pub skipped_locked: usize,
    pub observation_complete: bool,
}
impl ManagedReconciliation {
    pub(super) fn new(recovery: ManagedRecoveryReport, mut janitor: ManagedJanitorReport) -> Self {
        janitor.legacy.run_recovery.publishing_recovered = recovery.publishing_recovered;
        janitor.legacy.run_recovery.skipped_locked = janitor
            .legacy
            .run_recovery
            .skipped_locked
            .max(recovery.skipped_locked);
        Self { recovery, janitor }
    }
}
