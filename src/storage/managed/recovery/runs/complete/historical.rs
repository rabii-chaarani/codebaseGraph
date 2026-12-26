use super::{RecoveredRun, RecoveryProgress};
use crate::storage::managed::ManagedStore;

impl ManagedStore {
    pub(super) fn complete_historical_cleanup(
        &self,
        run: RecoveredRun<'_>,
        progress: &mut RecoveryProgress<'_>,
    ) {
        drop(run.lease);
        self.cleanup_recovered_run(
            run.path,
            run.resolution,
            progress
                .active
                .as_ref()
                .map(|generation| generation.generation_id.as_str()),
            progress.report,
        );
    }
}
