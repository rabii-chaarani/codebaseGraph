use crate::storage::managed::{
    reports::{ManagedJanitorReport, ManagedJanitorStage, ManagedPublication},
    write::ManagedWriteSession,
};
use crate::storage::run_workspace::{RunPhase, RunWorkspace};

impl ManagedWriteSession {
    pub(super) fn complete_publication(
        &self,
        workspace: RunWorkspace,
        mut janitor: ManagedJanitorReport,
    ) -> ManagedPublication {
        let generation_id = self.candidate.generation_id.clone();
        if self.base_generation.is_some() {
            janitor.defer_generation_collection();
        }
        #[cfg(test)]
        crate::storage::managed::faults::run_post_publication_hook(workspace.root());
        // These are the same resolved publication's independent optional
        // finalization steps. A failed journal update does not invent an extant
        // run if actual disposal subsequently succeeds.
        if let Err(error) =
            workspace.mark_phase(RunPhase::Published, Some(generation_id.clone()), None)
        {
            janitor.issue(ManagedJanitorStage::PublishedRunJournal, error, false);
        }
        if let Err(error) = workspace.finish() {
            janitor.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
            janitor.legacy.run_recovery.skipped_locked = 1;
        }
        ManagedPublication {
            generation_id,
            janitor,
        }
    }
}
