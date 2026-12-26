use crate::error::NativeError;
use std::{fs, io, path::PathBuf};

pub(super) fn observed_directory(
    entry: io::Result<fs::DirEntry>,
) -> Result<Option<PathBuf>, NativeError> {
    // A concurrent worker may remove a yielded workspace. Windows can report
    // that race at iteration or at file-type observation.
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    match entry.file_type() {
        Ok(kind) => Ok(kind.is_dir().then(|| entry.path())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
