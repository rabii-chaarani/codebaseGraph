use std::fs;
use std::path::Path;

use super::super::metadata::identity;

pub(crate) fn same_physical_path(a: &Path, b: &Path) -> bool {
    match (fs::symlink_metadata(a), fs::symlink_metadata(b)) {
        (Ok(a), Ok(b)) if identity(&a).is_some() => identity(&a) == identity(&b),
        _ => match (fs::canonicalize(a), fs::canonicalize(b)) {
            (Ok(a), Ok(b)) => a == b,
            _ => a == b,
        },
    }
}

pub(in crate::storage::inventory) fn physically_within(path: &Path, root: &Path) -> bool {
    path.ancestors()
        .any(|ancestor| same_physical_path(ancestor, root))
}
