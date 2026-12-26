use super::super::identity::key;
use std::path::{Path, PathBuf};

pub(in crate::storage) fn writer_lock_path(database: &Path, manifest: &Path) -> PathBuf {
    let parent = database.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!(".direct-publish-{}.lock", key(database, manifest)))
}
