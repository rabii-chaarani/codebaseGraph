mod candidate;
mod committed;
mod stale;

use self::candidate::journal_candidate_id;
use super::PublicationFailure;
#[cfg(test)]
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::{generation::ActiveGeneration, ManagedStore};
use crate::storage::run_workspace::RunJournal;
use std::path::Path;

#[derive(Debug)]
pub(in crate::storage::managed) enum RunResolution {
    Committed {
        #[cfg(test)]
        previous: Option<String>,
    },
    Obsolete {
        #[cfg(test)]
        published: GenerationPaths,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::managed) enum PublicationMode {
    Publish,
    Recover,
}

impl ManagedStore {
    pub(in crate::storage::managed) fn finish_run_transaction_locked(
        &self,
        journal: &RunJournal,
        run_root: &Path,
        active: &mut Option<ActiveGeneration>,
        mode: PublicationMode,
    ) -> Result<RunResolution, PublicationFailure> {
        self.verify_publication_registry()?;
        let candidate_id = journal_candidate_id(journal)?;
        let published = self
            .layout
            .generation(candidate_id)
            .map_err(PublicationFailure::before)?;
        let active_id = active
            .as_ref()
            .map(|current| current.generation_id.as_str());

        if active_id == Some(candidate_id) {
            return self.complete_active_replay(journal, &published);
        }
        if active_id != journal.base_generation_id.as_deref() {
            return self.resolve_stale_transaction(journal, active_id, published, mode);
        }

        self.promote_if_unpublished(candidate_id, run_root, &published)?;
        self.activate_transaction(journal, &published, active)
    }
}
