use super::DirectLayout;
use crate::error::NativeError;
use sha2::{Digest, Sha256};

impl DirectLayout {
    pub(crate) fn validate(&self) -> Result<(), NativeError> {
        self.db_path.parent().ok_or_else(|| {
            NativeError::InvalidInput("direct database path must have a parent".into())
        })?;
        self.manifest_path.parent().ok_or_else(|| {
            NativeError::InvalidInput("direct manifest path must have a parent".into())
        })?;
        Ok(())
    }

    pub(super) fn destination_key(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(self.db_path.to_string_lossy().as_bytes());
        digest.update([0]);
        digest.update(self.manifest_path.to_string_lossy().as_bytes());
        let hex: String = digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        hex[..16].to_string()
    }
}
