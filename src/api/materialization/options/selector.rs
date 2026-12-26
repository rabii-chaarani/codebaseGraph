use super::*;
impl MaterializeOptions {
    pub(in crate::api::materialization) fn selector(&self) -> RepoSelector {
        // Resolved generation paths are snapshot data. Forwarding them as
        // explicit overrides would open a Direct store inside that generation.
        let direct = self.storage_root.is_none();
        RepoSelector {
            repo_root: self.source_root.clone(),
            config_path: self.config.clone(),
            db_path: self.db.clone().filter(|_| direct),
            manifest_path: self.manifest.clone().filter(|_| direct),
        }
    }
}
