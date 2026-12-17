pub(super) struct Tables {
    pub statements: Vec<String>,
    pub rows: usize,
    pub unique: usize,
}
pub(super) struct WorkingFiles {
    pub merged: std::path::PathBuf,
    pub types: std::path::PathBuf,
}
impl WorkingFiles {
    pub(super) fn new(root: &std::path::Path) -> Self {
        Self {
            merged: root.join("merged-edges.bin"),
            types: root.join("node-types.bin"),
        }
    }
}
