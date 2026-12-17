mod prefix;
use super::envelope::{load_partition_file, ArtifactExpectations, ENVELOPE_FILE_NAME};
use super::keys::{is_valid_artifact_prefix, validate_artifact_key};
use super::ArtifactStore;
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use std::fs;

mod directory;
mod listing;
mod read;
mod root;
use directory::directory;
use root::ensure_artifact_root;
impl ArtifactStore {
    pub(crate) fn list_keys(&self) -> Result<Vec<String>, NativeError> {
        listing::list(&self.root)
    }
    #[cfg(test)]
    pub(crate) fn delete_key(&self, artifact_key: &str) -> Result<bool, NativeError> {
        if validate_artifact_key(artifact_key).is_err() {
            return Ok(false);
        }
        Err(NativeError::InvalidInput(
            "artifact_collection_requires_current_maintenance_authority".into(),
        ))
    }
}

#[cfg(test)]
#[test]
fn listing_requires_a_valid_key_matching_its_prefix() {
    let key = "ab".repeat(32);
    assert!(directory::matches_prefix(&key, "ab"));
    assert!(!directory::matches_prefix(&key, "ac"));
    assert!(!directory::matches_prefix("ab", "ab"));
}
