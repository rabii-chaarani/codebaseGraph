use super::*;
pub(super) fn create(path: &Path, request: &LadybugWritePhaseRequest) -> Result<bool, NativeError> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => request_file::write(file, request),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error.into()),
    }
}
