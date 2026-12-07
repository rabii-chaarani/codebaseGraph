use super::super::generation::validate_generation_id;
use crate::error::NativeError;
use std::path::{Path, PathBuf};

pub(crate) fn artifacts_root(path: &Path) -> PathBuf {
    path.join("artifacts")
}

pub(crate) fn generations_root(path: &Path) -> PathBuf {
    path.join("generations")
}

pub(crate) fn generation_root(path: &Path, id: &str) -> Result<PathBuf, NativeError> {
    validate_generation_id(id)?;
    Ok(generations_root(path).join(format!("gen-{id}")))
}
