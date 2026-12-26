mod entries;
mod metadata;

pub(super) use self::entries::visit_children;
pub(super) use self::metadata::{missing_ok, observed_without_symlinks};

use crate::error::NativeError;
use std::path::Path;

pub(super) fn validate_tree_has_no_symlinks(path: &Path) -> Result<(), NativeError> {
    if observed_without_symlinks(path)?.is_some_and(|metadata| metadata.is_dir()) {
        visit_children(path, validate_tree_has_no_symlinks)?;
    }
    Ok(())
}
