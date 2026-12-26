use crate::error::NativeError;
use crate::storage::layout::generation::{
    validate_generation_id, CandidateGenerationLayout, GenerationPaths,
};
use crate::storage::managed::{
    publication::{
        ready::{probe_ready, require_ready},
        PublicationFailure,
    },
    ManagedStore,
};
use crate::storage::run_workspace::RunJournal;
use std::path::Path;

pub(super) fn journal_candidate_id(journal: &RunJournal) -> Result<&str, PublicationFailure> {
    let before = PublicationFailure::before;
    let candidate = journal.candidate_generation_id.as_deref().ok_or_else(|| {
        before(NativeError::InvalidInput(
            "publishing run is missing its candidate generation".into(),
        ))
    })?;
    validate_generation_id(candidate).map_err(before)?;
    if let Some(base) = journal.base_generation_id.as_deref() {
        validate_generation_id(base).map_err(before)?;
    }
    Ok(candidate)
}

impl ManagedStore {
    pub(super) fn promote_if_unpublished(
        &self,
        candidate_id: &str,
        run_root: &Path,
        published: &GenerationPaths,
    ) -> Result<(), PublicationFailure> {
        let before = PublicationFailure::before;
        if probe_ready(published).map_err(before)? {
            return Ok(());
        }
        let staged = CandidateGenerationLayout::new(run_root.join("candidate"), candidate_id)
            .generation_paths();
        require_ready(&staged).map_err(before)?;
        self.promote_candidate_generation_locked(&staged, published)
            .map_err(PublicationFailure::ambiguous)
    }
}
