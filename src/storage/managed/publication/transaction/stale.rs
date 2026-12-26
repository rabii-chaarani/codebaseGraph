use super::{PublicationMode, RunResolution};
use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::{
    generation::errors::ManagedValidationError,
    publication::{ready::require_ready, PublicationFailure},
    ManagedStore,
};
use crate::storage::run_workspace::RunJournal;

impl ManagedStore {
    pub(super) fn resolve_stale_transaction(
        &self,
        journal: &RunJournal,
        active_id: Option<&str>,
        _published: GenerationPaths,
        mode: PublicationMode,
    ) -> Result<RunResolution, PublicationFailure> {
        let before = PublicationFailure::before;
        if mode == PublicationMode::Publish {
            return Err(before(stale_publish_error(journal, active_id)));
        }
        let current = active_id.ok_or_else(|| {
            before(NativeError::InvalidInput(
                "cannot resolve stale publishing evidence without a valid active generation".into(),
            ))
        })?;
        let current_paths = self.layout.generation(current).map_err(before)?;
        require_ready(&current_paths).map_err(before)?;
        Ok(RunResolution::Obsolete {
            #[cfg(test)]
            published: _published,
        })
    }
}

fn stale_publish_error(journal: &RunJournal, active_id: Option<&str>) -> NativeError {
    let error = ManagedValidationError::StaleBaseGeneration {
        expected: journal.base_generation_id.clone(),
        found: active_id.map(str::to_owned),
    };
    NativeError::InvalidInput(error.to_string())
}
