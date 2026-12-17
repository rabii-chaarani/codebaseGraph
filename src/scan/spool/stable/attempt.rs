use super::super::copy::copy_snapshot;
use super::{hash, NativeError, Path, SOURCE_SNAPSHOT_ATTEMPTS};
use crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile;

#[derive(Default)]
pub(super) struct Failures {
    last_error: Option<std::io::Error>,
    source_changed: bool,
}

pub(super) fn copy(
    failures: &mut Failures,
    source: &Path,
    temporary: &Path,
    destination: &Path,
    expected: &str,
) -> Option<(u64, Option<WorkspaceControlFile>)> {
    let (length, output, digest) =
        observe(failures, copy_snapshot(source, temporary, destination))?;
    let current = observe(failures, hash::sha256_file(source))?;
    if digest != expected || current != expected {
        failures.source_changed = true;
        return None;
    }
    Some((length, output))
}

fn observe<T>(failures: &mut Failures, result: std::io::Result<T>) -> Option<T> {
    result
        .map_err(|error| {
            failures.source_changed |= error.kind() == std::io::ErrorKind::NotFound;
            failures.last_error = Some(error);
        })
        .ok()
}

pub(super) fn into_error(failures: Failures, relative_path: &str) -> NativeError {
    if failures.source_changed {
        return NativeError::SourceChanged {
            path: relative_path.to_string(),
        };
    }
    let message = failures
        .last_error
        .map(|e| e.to_string())
        .unwrap_or_else(|| "unknown snapshot failure".to_string());
    NativeError::InvalidInput(format!(
            "source remained unstable after {SOURCE_SNAPSHOT_ATTEMPTS} snapshot attempts: {relative_path}: {message}"
        ))
}
