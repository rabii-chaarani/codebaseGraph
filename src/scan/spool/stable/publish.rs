use super::{hash, NativeError, Path};
use crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile;
use std::fs;

pub(super) fn finish(
    output: Option<WorkspaceControlFile>,
    temporary: &Path,
    destination: &Path,
    expected: &str,
    relative: &str,
) -> Result<(), NativeError> {
    if destination.exists() {
        if hash::sha256_file(destination)? != expected {
            return Err(NativeError::InvalidInput(format!(
                "source snapshot collision for {relative}"
            )));
        }
        drop(output);
        let _ = fs::remove_file(temporary);
    } else if let Some(output) = output {
        output.publish_recorded(destination)?;
    } else {
        fs::rename(temporary, destination)?;
    }
    Ok(())
}
