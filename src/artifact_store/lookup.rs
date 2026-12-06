use super::envelope::{load_partition_file, ArtifactExpectations, ENVELOPE_FILE_NAME};
use super::keys::{is_valid_artifact_prefix, validate_artifact_key};
use super::ArtifactStore;
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use std::fs;

impl ArtifactStore {
    pub(crate) fn load_partition(
        &self,
        artifact_key: &str,
        expected: &ArtifactExpectations<'_>,
    ) -> Result<Option<GraphPartition>, NativeError> {
        if validate_artifact_key(artifact_key).is_err() {
            return Ok(None);
        }
        let Some(_use_lease) =
            crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease::try_existing_shared_read(
                &self.root,
            )?
        else {
            return Ok(None);
        };
        use crate::storage::locks::{path_identity, RootedDirectory};
        let root = RootedDirectory::open_readonly_root(&self.root, path_identity(&self.root)?)?;
        let file = match root
            .open_directory_readonly(&artifact_key.as_bytes()[..2])
            .and_then(|prefix| prefix.open_directory_readonly(artifact_key.as_bytes()))
            .and_then(|directory| directory.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes()))
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        load_partition_file(file, artifact_key, expected)
    }

    pub(crate) fn list_keys(&self) -> Result<Vec<String>, NativeError> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        ensure_artifact_root(&self.root)?;

        let mut keys = Vec::new();
        for prefix_entry in fs::read_dir(&self.root)? {
            let prefix_entry = prefix_entry?;
            let prefix_type = prefix_entry.file_type()?;
            if prefix_type.is_symlink() {
                return Err(NativeError::InvalidInput(format!(
                    "refusing to inspect symlinked artifact path {}",
                    prefix_entry.path().display()
                )));
            }
            if !prefix_type.is_dir() {
                continue;
            }
            let prefix_name = prefix_entry.file_name();
            let prefix = prefix_name.to_string_lossy();
            if prefix.starts_with(".tmp-") || !is_valid_artifact_prefix(&prefix) {
                continue;
            }
            for artifact_entry in fs::read_dir(prefix_entry.path())? {
                let artifact_entry = artifact_entry?;
                let artifact_type = artifact_entry.file_type()?;
                if artifact_type.is_symlink() {
                    return Err(NativeError::InvalidInput(format!(
                        "refusing to inspect symlinked artifact path {}",
                        artifact_entry.path().display()
                    )));
                }
                if !artifact_type.is_dir() {
                    continue;
                }
                let key = artifact_entry.file_name().to_string_lossy().to_string();
                if validate_artifact_key(&key).is_ok() && key.starts_with(prefix.as_ref()) {
                    keys.push(key);
                }
            }
        }
        keys.sort();
        Ok(keys)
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

fn ensure_artifact_root(root: &std::path::Path) -> Result<(), NativeError> {
    if !root.exists() {
        return Ok(());
    }
    let metadata = fs::symlink_metadata(root)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(NativeError::InvalidInput(format!(
            "artifact root must be a real directory: {}",
            root.display()
        )));
    }
    Ok(())
}
