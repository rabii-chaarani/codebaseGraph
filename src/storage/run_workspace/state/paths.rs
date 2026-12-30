use crate::storage::run_workspace::RunWorkspace;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;

impl RunWorkspace {
    #[cfg(test)]
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    #[cfg(test)]
    pub(crate) fn staging_root(&self) -> PathBuf {
        self.root.join("staging")
    }

    #[cfg(test)]
    pub(crate) fn candidate_root(&self) -> PathBuf {
        self.root.join("candidate")
    }

    pub(crate) fn journal_path(&self) -> PathBuf {
        self.root.join("journal.json")
    }
}
