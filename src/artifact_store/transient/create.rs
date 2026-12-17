use super::*;
use crate::artifact_store::keys::{hex_lower, validate_artifact_key};
use crate::storage::{locks, maintenance::lifecycle::controls::WorkspaceControlFile};
impl TransientPartition {
    pub(crate) fn create(
        staging: &std::path::Path,
        key: &str,
        partition: &GraphPartition,
    ) -> Result<Self, NativeError> {
        use crate::process_lifecycle::FreshLifecycleFile;
        validate_artifact_key(key)?;
        let parent = locks::path_identity(staging)?;
        let mut operation = [0; 32];
        getrandom::fill(&mut operation).map_err(|_| {
            NativeError::InvalidInput("transient_artifact_nonce_unavailable".into())
        })?;

        let path = temporary_path(staging, &operation);
        let fresh = FreshLifecycleFile::create(&path).map_err(NativeError::InvalidInput)?;
        let mut owner = Self {
            path: path.clone(),
            parent,
            identity: locks::file_identity(fresh.file())?,
            nonce: None,
            stamp: None,
            key: key.into(),
        };
        let output = WorkspaceControlFile::from_created(fresh, &path);

        owner.nonce = super::nonce::bind(&output, operation)?;
        owner.persist(output, partition)?;
        Ok(owner)
    }
}
pub(super) fn temporary_path(staging: &std::path::Path, operation: &[u8; 32]) -> PathBuf {
    staging.join(format!(".partition-fallback-{}.json", hex_lower(operation)))
}
