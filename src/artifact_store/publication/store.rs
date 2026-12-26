use super::*;
impl ArtifactStore {
    pub(crate) fn store_partition(
        &self,
        artifact_key: &str,
        partition: &GraphPartition,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        validate_artifact_key(artifact_key)?;
        let _publication = self
            .publication
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Hold actual root/use and reference activity through every producer
        // write, publication, equality check and exact-created-leaf cleanup.
        let mutation =
            crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_producing(
                &self.root,
            )?;

        validate::partition(artifact_key, partition)?;
        let root = RootedDirectory::open(&self.root, path_identity(&self.root)?)?;
        lease::publish(&mutation, &self.root, &root, artifact_key, partition)
    }
}
