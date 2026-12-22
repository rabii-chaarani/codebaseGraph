use super::*;
impl ArtifactStore {
    pub(crate) fn load_partition(
        &self,
        artifact_key: &str,
        expected: &ArtifactExpectations<'_>,
    ) -> Result<Option<GraphPartition>, NativeError> {
        self.load_version(artifact_key, expected, super::super::Format::Current)
    }

    pub(crate) fn load_version(
        &self,
        artifact_key: &str,
        expected: &ArtifactExpectations<'_>,
        format: super::super::Format,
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
        load_partition_file(file, artifact_key, expected, format)
    }
}
