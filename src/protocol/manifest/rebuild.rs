use super::ManifestDiff;

impl ManifestDiff {
    /// Return the source paths that need materialization in deterministic order.
    /// Deleted files are handled separately during graph reconciliation.
    pub fn rebuild_paths(&self) -> Vec<String> {
        let mut paths: Vec<_> = self.added.iter().chain(&self.modified).cloned().collect();
        paths.sort();
        paths
    }
}
