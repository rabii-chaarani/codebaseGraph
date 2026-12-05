use super::DirectLayout;
use crate::error::NativeError;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn artifact_root_for(database: &Path, manifest: &Path) -> PathBuf {
    DirectLayout::new(database, manifest).artifact_root_path()
}

impl DirectLayout {
    pub(crate) fn ensure_parents(&self) -> Result<(), NativeError> {
        for parent in [self.db_path(), self.manifest_path()]
            .into_iter()
            .filter_map(Path::parent)
        {
            fs::create_dir_all(parent)?;
        }
        Ok(())
    }

    pub(crate) fn journal_path(&self) -> PathBuf {
        self.db_parent().join(format!(
            ".direct-publish-{}.journal.json",
            self.destination_key()
        ))
    }

    pub(crate) fn registration_path(&self) -> PathBuf {
        self.db_parent().join(format!(
            ".direct-registration-{}.json",
            self.destination_key()
        ))
    }

    pub(crate) fn artifact_root_path(&self) -> PathBuf {
        self.db_parent()
            .join(format!(".direct-artifacts-{}", self.destination_key()))
    }
}
