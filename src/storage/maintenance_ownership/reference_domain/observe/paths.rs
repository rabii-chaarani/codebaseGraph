use std::path::PathBuf;

use crate::error::NativeError;

use super::super::super::absolute;

pub(super) fn absolute_roots(
    roots: &[Option<PathBuf>; 2],
) -> Result<[Option<PathBuf>; 2], NativeError> {
    Ok([
        roots[0].as_deref().map(absolute).transpose()?,
        roots[1].as_deref().map(absolute).transpose()?,
    ])
}
