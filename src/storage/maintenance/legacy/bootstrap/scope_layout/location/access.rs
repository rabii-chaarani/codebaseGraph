use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use std::path::Path;

impl PreparedLegacyScope {
    pub(crate) fn artifact_root(&self) -> &Path {
        &self.location.artifact
    }
    pub(crate) fn database_path(&self) -> &Path {
        &self.location.database
    }
    pub(crate) fn manifest_path(&self) -> &Path {
        &self.location.manifest
    }
}
