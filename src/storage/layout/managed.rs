mod controls;
pub(crate) mod paths;
mod provision;

use super::generation::{validate_generation_id, GenerationPaths};
use crate::error::NativeError;
use std::path::{Path, PathBuf};

/// Paths beneath one managed storage root. Constructing the layout has no
/// filesystem effects. Provisioning is performed explicitly by the writer.
#[derive(Debug, Clone)]
pub(crate) struct ManagedLayout {
    storage_root: PathBuf,
}

impl ManagedLayout {
    pub(crate) fn new(storage_root: impl Into<PathBuf>) -> Self {
        // Do not resolve or create paths during read-only layout discovery.
        Self {
            storage_root: storage_root.into(),
        }
    }

    pub(crate) fn storage_root(&self) -> &Path {
        &self.storage_root
    }

    pub(crate) fn into_storage_root(self) -> PathBuf {
        self.storage_root
    }

    pub(crate) fn active_pointer_path(&self) -> PathBuf {
        self.storage_root.join("active.json")
    }

    pub(crate) fn generations_root(&self) -> PathBuf {
        self.storage_root.join("generations")
    }

    pub(crate) fn phase_workspace_root(&self) -> PathBuf {
        // Phase evidence outlives disposable runs and candidate generations.
        self.storage_root.join("phases")
    }

    pub(crate) fn runs_root(&self) -> PathBuf {
        self.storage_root.join("runs")
    }

    pub(crate) fn artifacts_root(&self) -> PathBuf {
        paths::artifacts_root(&self.storage_root)
    }

    pub(crate) fn generation(
        &self,
        generation_id: impl AsRef<str>,
    ) -> Result<GenerationPaths, NativeError> {
        // The identifier can come from a persisted pointer or recovery journal.
        // Check it before joining it to the owned generations directory.
        let generation_id = generation_id.as_ref().to_owned();
        validate_generation_id(&generation_id)?;
        Ok(GenerationPaths::new(
            self.generations_root().join(format!("gen-{generation_id}")),
            generation_id,
        ))
    }
}
