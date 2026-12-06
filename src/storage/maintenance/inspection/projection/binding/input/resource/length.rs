use super::{Path, ProjectionFailure};
#[cfg(not(windows))]
use crate::storage::maintenance::inspection::projection::binding::selectors::PATH_BYTES;

pub(super) fn check(path: &Path) -> Result<(), ProjectionFailure> {
    #[cfg(windows)]
    let too_long = {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str().encode_wide().count() >= 32768
    };
    #[cfg(not(windows))]
    let too_long = path.as_os_str().as_encoded_bytes().len() >= PATH_BYTES;
    if too_long {
        return Err(ProjectionFailure::InvalidString);
    }
    Ok(())
}
