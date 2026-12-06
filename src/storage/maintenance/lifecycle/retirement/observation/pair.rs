use super::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};

pub(in crate::storage::maintenance::lifecycle::retirement) fn regular_identity(
    path: &std::path::Path,
) -> Result<Option<FileIdentity>, NativeError> {
    match std::fs::symlink_metadata(path) {
        Ok(m) => {
            if !m.is_file() || m.file_type().is_symlink() {
                return Ok(None);
            }
            Ok(Some(path_identity(path)?))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
