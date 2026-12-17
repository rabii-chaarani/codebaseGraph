use super::*;
impl RepositoryIdentity {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let current_selector = bind_repo_selector(&RepoSelector {
            repo_root: Some(self.repo_root.clone()),
            config_path: self.config_path.clone(),
            db_path: self
                .explicit_db_path
                .then(|| self.direct_db_path.clone())
                .flatten(),
            manifest_path: self
                .explicit_manifest_path
                .then(|| self.direct_manifest_path.clone())
                .flatten(),
        })?;
        let current = Self::capture_bound(&current_selector)?;
        self.compare(&current)
    }
    fn compare(&self, current: &Self) -> Result<(), String> {
        if current == self {
            return Ok(());
        }
        if current.repo_root != self.repo_root {
            return Err(format!(
                "repository root changed; expected {}, current {}",
                self.repo_root.display(),
                current.repo_root.display()
            ));
        }
        if current.storage_root != self.storage_root {
            return Err(format!(
                "repository storage root changed; expected {}, current {}",
                display(self.storage_root.as_deref()),
                display(current.storage_root.as_deref())
            ));
        }
        Err(format!(
            "repository identity changed; restart the coordinator (expected config {}, current config {})",
display(self.config_path.as_deref()),display(current.config_path.as_deref())
        ))
    }
}
pub(super) fn display(path: Option<&Path>) -> String {
    path.map(|p| p.display().to_string())
        .unwrap_or_else(|| "none".to_string())
}
impl RepositoryIdentity {
    pub(crate) fn capture(selector: &RepoSelector) -> Result<Self, String> {
        let selector = bind_repo_selector(selector)?;
        Self::capture_bound(&selector)
    }
}
