mod candidate;
pub(in crate::storage) mod file_evidence;
mod id;
pub(in crate::storage) mod identifier;
#[cfg(test)]
mod provision;

pub(crate) use self::candidate::CandidateGenerationLayout;
pub(crate) use self::id::{managed_generation_id, validate_generation_id};

use std::path::{Path, PathBuf};

/// The on-disk file names shared by a candidate and its published generation.
#[derive(Debug, Clone)]
pub(crate) struct GenerationPaths {
    root: PathBuf,
    generation_id: String,
}

impl GenerationPaths {
    pub(crate) fn new(root: impl Into<PathBuf>, generation_id: impl Into<String>) -> Self {
        // Candidates can use a private root before the managed store gives
        // the same generation its final location.
        Self {
            root: root.into(),
            generation_id: generation_id.into(),
        }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn generation_id(&self) -> &str {
        &self.generation_id
    }

    pub(crate) fn db_path(&self) -> PathBuf {
        self.root.join("graph.ldb")
    }

    pub(crate) fn manifest_path(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    pub(crate) fn metadata_path(&self) -> PathBuf {
        self.root.join("metadata.json")
    }

    pub(crate) fn ready_path(&self) -> PathBuf {
        // Data and metadata can exist before publication marks them ready.
        self.root.join("READY")
    }

    #[cfg(test)]
    pub(crate) fn retired_path(&self) -> PathBuf {
        self.root.join("retired.json")
    }

    pub(crate) fn lease_path(&self) -> PathBuf {
        // A reader retains this lease across changes to the active pointer.
        self.root.join("lease.lock")
    }
}
