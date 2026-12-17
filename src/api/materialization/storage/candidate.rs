use super::*;
pub(super) fn cleanup_direct_candidate(session: &DirectWriteSession) -> Result<(), String> {
    crate::storage::containment::ensure_registry_empty(&session.phase_workspace_root())?;
    let mut cleanup_errors = Vec::new();
    for path in [
        session.db_candidate_path(),
        session.manifest_candidate_path(),
    ] {
        if let Err(error) = remove::remove_path_if_exists(&path) {
            cleanup_errors.push(error);
        }
    }
    for suffix in DIRECT_DB_SIDECAR_SUFFIXES {
        let sidecar = PathBuf::from(format!(
            "{}.{}",
            session.db_candidate_path().display(),
            suffix
        ));
        if let Err(error) = remove::remove_path_if_exists(&sidecar) {
            cleanup_errors.push(error);
        }
    }
    if cleanup_errors.is_empty() {
        Ok(())
    } else {
        Err(cleanup_errors.join("; "))
    }
}
