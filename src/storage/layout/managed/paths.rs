use std::path::{Path, PathBuf};

pub(crate) fn artifacts_root(path: &Path) -> PathBuf {
    path.join("artifacts")
}
