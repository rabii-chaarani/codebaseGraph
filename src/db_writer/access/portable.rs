use super::*;

pub(super) fn check_prefix(_: &Path, _: &str) -> Result<(), NativeError> {
    Ok(())
}

pub(super) fn check_encoding(_: &Path) -> Result<(), NativeError> {
    Ok(())
}

pub(super) fn normalize(absolute: PathBuf) -> Result<PathBuf, NativeError> {
    // ParentDir was excluded before resolving the absolute path.
    Ok(absolute.components().collect())
}
