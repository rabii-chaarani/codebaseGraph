use crate::storage::managed::{
    generation::ActiveGeneration,
    reports::{ManagedJanitorReport, ManagedRecoveryReport},
};

pub(super) struct RecoveryProgress<'a> {
    pub(super) required_replay_complete: bool,
    pub(super) active: &'a mut Option<ActiveGeneration>,
    pub(super) report: &'a mut ManagedJanitorReport,
    pub(super) recovery: &'a mut ManagedRecoveryReport,
}

impl RecoveryProgress<'_> {
    pub(super) fn skipped_lock(&mut self) {
        self.required_replay_complete = false;
        self.record_skip();
    }

    fn record_skip(&mut self) {
        // Carry the live-owner count in both the typed and legacy health reports.
        self.report.legacy.run_recovery.skipped_locked += 1;
        self.recovery.skipped_locked += 1;
        self.recovery.observation_complete = false;
    }

    pub(super) fn skipped_scope(&mut self) {
        // Unproven scope also invalidates the optional cleanup observation.
        self.record_skip();
        self.report.observation_complete = false;
    }

    pub(super) fn replayed(&mut self) {
        // Required replay and optional cleanup can finish in different passes.
        self.report.legacy.run_recovery.publishing_recovered += 1;
        self.recovery.publishing_recovered += 1;
    }
}
