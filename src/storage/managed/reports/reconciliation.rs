use super::ManagedJanitorReport;

#[derive(Debug)]
pub(crate) struct ManagedReconciliation {
    // An unscoped legacy directory makes the health observation partial but
    // cannot publish into this domain. It must not block a refresh.
    pub(in crate::storage::managed) required_replay_complete: bool,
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
    pub(in crate::storage::managed) fn new(
        recovery: ManagedRecoveryReport,
        mut janitor: ManagedJanitorReport,
    ) -> Self {
        // A completed recovery can contribute evidence beyond the janitor observation.
        janitor.legacy.run_recovery.publishing_recovered = recovery.publishing_recovered;
        janitor.legacy.run_recovery.skipped_locked = janitor
            .legacy
            .run_recovery
            .skipped_locked
            .max(recovery.skipped_locked);
        Self {
            required_replay_complete: recovery.observation_complete,
            recovery,
            janitor,
        }
    }
}
