use super::ConfigField;

impl ConfigField {
    pub(in crate::storage::maintenance::inspection::projection::config) fn index(self) -> usize {
        self as usize
    }
    pub(in crate::storage::maintenance::inspection::projection::config) fn key(
        bytes: &[u8],
    ) -> Option<Self> {
        match bytes {
            b"schema_version" => Some(Self::SchemaVersion),
            b"repo_root" => Some(Self::Repository),
            b"storage_root" => Some(Self::Storage),
            b"database_path" => Some(Self::Database),
            b"manifest_path" => Some(Self::Manifest),
            _ => None,
        }
    }
}
