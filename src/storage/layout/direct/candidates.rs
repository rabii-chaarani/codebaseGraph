use super::DirectLayout;
use crate::storage::layout::sidecars::direct_bundle_paths;
use std::path::{Path, PathBuf};

impl DirectLayout {
    pub(crate) fn db_candidate_path(&self) -> PathBuf {
        sibling_candidate_path(&self.db_path)
    }

    pub(crate) fn manifest_candidate_path(&self) -> PathBuf {
        sibling_candidate_path(&self.manifest_path)
    }

    pub(crate) fn candidate_paths(&self) -> Vec<PathBuf> {
        let mut candidates = direct_bundle_paths(&self.db_candidate_path());
        candidates.push(self.manifest_candidate_path());
        candidates
    }
}

fn sibling_candidate_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "graph".to_string());
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(".{file_name}.candidate"))
}
