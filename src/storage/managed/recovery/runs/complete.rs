#[cfg(test)]
mod historical;
mod record;

use super::super::RecoveryMode;
use super::progress::RecoveryProgress;
use crate::storage::locks::LockedFile;
use crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::{
    publication::transaction::RunResolution, reports::ManagedJanitorStage, ManagedStore,
};
use crate::storage::run_workspace::RunJournal;
use std::path::Path;

pub(super) struct RecoveredRun<'a> {
    pub(super) path: &'a Path,
    pub(super) lease: LockedFile,
    pub(super) registration: Option<WorkspaceRegistration>,
    pub(super) journal: &'a RunJournal,
    pub(super) resolution: Option<RunResolution>,
}

impl ManagedStore {
    pub(super) fn complete_run(
        &self,
        run: RecoveredRun<'_>,
        progress: &mut RecoveryProgress<'_>,
        mode: RecoveryMode,
        mutation: &ReferenceMutation<'_>,
    ) {
        match mode {
            RecoveryMode::Required => retain_run(run, progress, mutation),
            #[cfg(test)]
            RecoveryMode::Cleanup => self.complete_historical_cleanup(run, progress),
        }
    }
}

fn retain_run(
    mut run: RecoveredRun<'_>,
    progress: &mut RecoveryProgress<'_>,
    mutation: &ReferenceMutation<'_>,
) {
    if let (Some(registration), Some(resolution)) = (run.registration.take(), run.resolution.take())
    {
        let active_id = progress
            .active
            .as_ref()
            .map(|active| active.generation_id.as_str());
        if let Err(error) =
            record::record_recovered_run(&run, &registration, mutation, resolution, active_id)
        {
            progress
                .report
                .issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
        }
    }
    // The bounded collector will revisit retained work. It was observed under
    // the actual run lease, so retention does not imply a live owner.
    progress.report.pending = true;
    progress.report.observation_complete = false;
}
