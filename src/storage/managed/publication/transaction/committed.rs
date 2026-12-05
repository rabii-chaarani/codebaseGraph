use super::RunResolution;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::{
    generation::ActiveGeneration,
    publication::{
        durability::sync_generation_and_parent, ready::require_ready, PublicationFailure,
    },
    ManagedStore,
};
use crate::storage::run_workspace::RunJournal;

impl ManagedStore {
    pub(super) fn complete_active_replay(
        &self,
        journal: &RunJournal,
        published: &GenerationPaths,
    ) -> Result<RunResolution, PublicationFailure> {
        let ambiguous = PublicationFailure::ambiguous;
        require_ready(published).map_err(ambiguous)?;
        // A readable pointer can precede the mandatory directory barriers.
        sync_generation_and_parent(published.root()).map_err(ambiguous)?;
        self.complete_root_sync().map_err(ambiguous)?;
        Ok(committed(journal))
    }

    pub(super) fn activate_transaction(
        &self,
        journal: &RunJournal,
        published: &GenerationPaths,
        active: &mut Option<ActiveGeneration>,
    ) -> Result<RunResolution, PublicationFailure> {
        let ambiguous = PublicationFailure::ambiguous;
        // Published-only recovery must complete promotion's barriers first.
        sync_generation_and_parent(published.root()).map_err(ambiguous)?;
        *active = Some(
            self.activate_published_generation_locked(published)
                .map_err(ambiguous)?,
        );
        Ok(committed(journal))
    }
}

fn committed(_journal: &RunJournal) -> RunResolution {
    RunResolution::Committed {
        #[cfg(test)]
        previous: _journal.base_generation_id.clone(),
    }
}
