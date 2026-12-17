use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn request_db_path(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.db_candidate_path(),
            Self::Managed { session, .. } => session.candidate_db_path(),
        }
    }

    pub(in crate::api::materialization) fn request_manifest_path(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.manifest_candidate_path(),
            Self::Managed { session, .. } => session.candidate_manifest_path(),
        }
    }

    pub(in crate::api::materialization) fn staging_root(&self) -> PathBuf {
        match self {
            Self::Direct { workspace, .. } => workspace.staging_root(),
            Self::Managed { session, .. } => session.staging_root().unwrap_or_else(|| {
                run_root_from_candidate(session.candidate.paths().root()).join("staging")
            }),
        }
    }
}
pub(in crate::api::materialization) fn run_root_from_candidate(candidate_root: &Path) -> PathBuf {
    candidate_root
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| candidate_root.to_path_buf())
}
