use super::NativeSyntaxMaterializationRequest;
use crate::error::NativeError;
use std::path::{Path, PathBuf};

impl NativeSyntaxMaterializationRequest {
    pub(crate) fn resolved_artifact_root(&self) -> PathBuf {
        if !self.artifact_root.trim().is_empty() {
            return PathBuf::from(&self.artifact_root);
        }

        let staging_dir = Path::new(&self.staging_dir);
        if let Some(parent) = staging_dir.parent() {
            return parent.join("artifacts");
        }

        let db_path = Path::new(&self.db_path);
        if let Some(parent) = db_path.parent() {
            return parent.join("artifacts");
        }

        staging_dir.join("artifacts")
    }

    pub(crate) fn validate_execution_options(&self) -> Result<(), NativeError> {
        if self.spill_chunk_mib == 0 || self.max_parallelism == 0 {
            return Err(NativeError::InvalidInput(
                "spill_chunk_mib and max_parallelism must be positive".to_string(),
            ));
        }
        Ok(())
    }
}
