use std::path::{Path, PathBuf};

use super::super::identity;

pub(crate) struct DirectWorkerPaths<'a> {
    parent: &'a Path,
    key: String,
}

impl<'a> DirectWorkerPaths<'a> {
    pub(crate) fn new(database: &'a Path, manifest: &Path) -> Self {
        // Use the same parent fallback as DirectLayout, and keep the raw
        // configured spelling when deriving the coordination fingerprint.
        Self {
            parent: database.parent().unwrap_or_else(|| Path::new(".")),
            key: identity::key(database, manifest),
        }
    }

    pub(crate) fn lock_path(&self) -> PathBuf {
        self.parent
            .join(format!(".direct-worker-{}.lock", self.key))
    }

    pub(crate) fn worker_root(&self) -> PathBuf {
        // This registry owns worker paths and their phase subdirectory.
        self.parent.join(format!(".direct-workers-{}", self.key))
    }

    pub(crate) fn phase_root(&self) -> PathBuf {
        self.worker_root().join("phases")
    }
}
