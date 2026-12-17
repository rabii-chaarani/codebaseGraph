use super::AuthoringError;
impl AuthoringError {
    pub fn bundle_not_found(bundle_id: &str) -> Self {
        Self::new(
            "bundle_not_found",
            format!("bundle `{bundle_id}` is not configured"),
        )
    }

    pub fn bundle_exists(path: &str) -> Self {
        Self::new("bundle_exists", format!("bundle `{path}` already exists"))
    }

    pub fn concept_not_found(path: &str) -> Self {
        Self::new(
            "concept_not_found",
            format!("concept `{path}` does not exist"),
        )
    }

    pub fn concept_exists(path: &str) -> Self {
        Self::new("concept_exists", format!("concept `{path}` already exists"))
    }

    pub fn path_outside_repository(path: &str) -> Self {
        Self::new(
            "path_outside_repository",
            format!("path `{path}` is outside the configured authoring roots"),
        )
    }
}
