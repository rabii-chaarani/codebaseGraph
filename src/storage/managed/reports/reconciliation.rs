use super::ManagedJanitorReport;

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
        Self { recovery, janitor }
    }
}
