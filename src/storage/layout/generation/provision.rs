use super::GenerationPaths;
use crate::error::NativeError;
use std::fs;

impl GenerationPaths {
    pub(crate) fn ensure_root(&self) -> Result<(), NativeError> {
        fs::create_dir_all(&self.root)?;
        Ok(())
    }
}
