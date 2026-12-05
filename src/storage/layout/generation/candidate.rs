use super::GenerationPaths;
use std::path::PathBuf;

/// A run's private location for a generation before publication.
#[derive(Debug, Clone)]
pub(crate) struct CandidateGenerationLayout {
    root: PathBuf,
    generation_id: String,
}

impl CandidateGenerationLayout {
    pub(crate) fn new(root: impl Into<PathBuf>, generation_id: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            generation_id: generation_id.into(),
        }
    }

    pub(crate) fn generation_paths(&self) -> GenerationPaths {
        // Use the published name inside the private run directory as well.
        GenerationPaths::new(
            self.root.join(format!("gen-{}", self.generation_id)),
            self.generation_id.clone(),
        )
    }
}
