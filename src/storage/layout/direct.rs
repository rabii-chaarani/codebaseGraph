pub(crate) mod bundle;
mod candidates;
pub(crate) mod controls;
mod identity;

use crate::error::NativeError;
use std::path::{Path, PathBuf};

/// The database and manifest spelling define the Direct destination identity,
/// including the publication journal and the independent coordination paths.
#[derive(Debug, Clone)]
pub(crate) struct DirectLayout {
    db_path: PathBuf,
    manifest_path: PathBuf,
}

impl DirectLayout {
    pub(crate) fn new(db_path: impl Into<PathBuf>, manifest_path: impl Into<PathBuf>) -> Self {
        // Preserve the configured spelling because persistent journals and locks use it.
        Self {
            db_path: db_path.into(),
            manifest_path: manifest_path.into(),
        }
    }

    pub(crate) fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub(crate) fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    fn db_parent(&self) -> &Path {
        self.db_path.parent().unwrap_or_else(|| Path::new("."))
    }

    pub(crate) fn validate(&self) -> Result<(), NativeError> {
        // Both addresses need a containing directory before a destination
        // can be registered or acquire coordination for publication.
        self.db_path.parent().ok_or_else(|| {
            NativeError::InvalidInput("direct database path must have a parent".into())
        })?;
        self.manifest_path.parent().ok_or_else(|| {
            NativeError::InvalidInput("direct manifest path must have a parent".into())
        })?;
        Ok(())
    }

    pub(super) fn destination_key(&self) -> String {
        identity::key(&self.db_path, &self.manifest_path)
    }
}
