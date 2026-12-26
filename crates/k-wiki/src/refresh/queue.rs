use super::*;
impl RefreshCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue(&mut self, change: RepositoryChange) {
        let bundle_id = change.bundle_id;
        let path = normalize_relative_path(&change.path);
        self.pending.entry(bundle_id).or_default().insert(path);
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn last_failure(&self) -> &[Diagnostic] {
        &self.last_failure
    }
}
fn normalize_relative_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}
