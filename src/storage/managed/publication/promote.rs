use super::durability::sync_generation_and_parent;
use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::{generation::bundle::validate_ready_generation, ManagedStore};
use std::fs;

impl ManagedStore {
    pub(in crate::storage::managed) fn promote_candidate_generation_locked(
        &self,
        staged: &GenerationPaths,
        published: &GenerationPaths,
    ) -> Result<(), NativeError> {
        validate_ready_generation(staged)?;
        if published.root().exists() {
            return Err(NativeError::InvalidInput(format!(
                "generation destination already exists: {}",
                published.root().display()
            )));
        }
        if let Some(parent) = published.root().parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(staged.root(), published.root())?;
        sync_generation_and_parent(published.root())?;
        Ok(())
    }
}
