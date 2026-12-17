use super::*;
impl RepositoryEvent {
    pub(super) fn paths(&self) -> [&str; 2] {
        match self {
            Self::Created { path } | Self::Modified { path } | Self::Deleted { path } => [path, ""],
            Self::Renamed { from, to } => [from, to],
        }
    }
}

impl WatchedBundle {
    pub fn new(bundle_id: impl Into<String>, root: impl AsRef<str>) -> Result<Self, String> {
        let root = paths::normalize_repository_path(root.as_ref())
            .filter(|root| !root.is_empty())
            .ok_or_else(|| "bundle root must be a safe repository-relative path".to_string())?;
        Ok(Self {
            bundle_id: bundle_id.into(),
            root,
        })
    }
}

impl RefreshFailure {
    pub fn new(code: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            retryable,
        }
    }
}
