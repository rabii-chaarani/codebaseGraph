use super::*;
use crate::storage::maintenance::inspection::native_projection::matches_checkpoint;
pub(super) fn cleanup_direct_candidate(session: &DirectWriteSession) -> Result<(), String> {
    session
        .clear_interrupted_checkpoint(matches_checkpoint)
        .map_err(|error| error.to_string())?;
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
