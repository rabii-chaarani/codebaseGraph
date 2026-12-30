use std::path::{Path, PathBuf};

pub(super) struct WorkingFiles {
    pub merged: PathBuf,
    pub types: PathBuf,
}
impl WorkingFiles {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            merged: root.join("merged-edges.bin"),
            types: root.join("node-types.bin"),
        }
    }
}
