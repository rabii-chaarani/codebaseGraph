use crate::storage::containment::paths::real_directory;
use std::{fs, path::Path};

// Only the empty directory created immediately before installing the lease
// can be retired with missing evidence.
pub(in crate::storage::containment::lifecycle) fn prelease_directory_is_empty(
    path: &Path,
    allow_lease: bool,
) -> bool {
    real_directory(path)
        && fs::read_dir(path).is_ok_and(|mut entries| {
            entries
                .all(|entry| entry.is_ok_and(|entry| allow_lease && entry.file_name() == "lease"))
        })
}
