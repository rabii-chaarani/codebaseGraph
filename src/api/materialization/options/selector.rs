use super::*;
impl MaterializeOptions {
    pub(super) fn selector(&self) -> RepoSelector {
        RepoSelector {
            repo_root: self.source_root.clone(),
            config_path: self.config.clone(),
            db_path: self.db.clone(),
            manifest_path: self.manifest.clone(),
        }
    }
}
