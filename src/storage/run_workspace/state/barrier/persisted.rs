use crate::error::NativeError;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(in crate::storage) fn ensure_persisted_cleanup_allowed(root: &Path) -> Result<(), NativeError> {
    let bytes = match fs::read(root.join("cleanup-barrier.json")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    let barrier: PathBuf = serde_json::from_slice(&bytes).map_err(|e| {
        NativeError::InvalidInput(format!(
            "containment_unknown: invalid run cleanup barrier: {e}"
        ))
    })?;
    if !barrier.is_absolute() {
        return Err(NativeError::InvalidInput(
            "containment_unknown: run cleanup barrier has no absolute origin".to_string(),
        ));
    }
    crate::storage::containment::ensure_registry_empty(&barrier).map_err(NativeError::InvalidInput)
}
