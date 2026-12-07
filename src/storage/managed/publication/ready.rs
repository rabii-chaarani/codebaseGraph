use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::generation::bundle::validate_ready_generation;
use std::fs;

pub(super) fn probe_ready(paths: &GenerationPaths) -> Result<bool, NativeError> {
    let metadata = match fs::symlink_metadata(paths.root()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
        Ok(metadata) => metadata,
    };
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "invalid generation root {}",
            paths.root().display()
        )));
    }
    validate_ready_generation(paths)?;
    Ok(true)
}

pub(super) fn require_ready(paths: &GenerationPaths) -> Result<(), NativeError> {
    probe_ready(paths)?.then_some(()).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "required generation is absent: {}",
            paths.root().display()
        ))
    })
}
