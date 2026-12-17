use super::request_file::{fallback, record};
use super::*;

pub(super) fn create(
    path: &Path,
    request: &LadybugWritePhaseRequest,
    tracked: bool,
) -> Result<bool, NativeError> {
    if !tracked {
        return plain::create(path, request);
    }
    match crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile::create_new(path) {
        Ok(Some(output)) => record(output, request)?,
        Ok(None) => fallback(path, request)?,
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            return Ok(false)
        }
        Err(error) => return Err(error),
    }
    Ok(true)
}
