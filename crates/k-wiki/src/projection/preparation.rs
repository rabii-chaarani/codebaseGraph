use super::*;
impl PreparedBundle {
    pub(super) fn from_publication(
        publication: &BundlePublication,
    ) -> Result<Self, ProjectionStoreError> {
        let mut bundle = publication.bundle.clone();
        bundle.normalize();

        let projection_bytes = stable_json_bytes(&bundle)?;
        let content_hash = stable_bundle_hash(
            &projection_bytes,
            publication.search_artifact.as_deref(),
            &publication.dependency_index,
        )?;
        let output_hash =
            stable_output_hash(&projection_bytes, publication.search_artifact.as_deref());

        Ok(Self {
            bundle_id: bundle.id.clone(),
            root_path: bundle.root_path.clone(),
            source_revision: bundle.source_revision.clone(),
            dependency_index: publication.dependency_index.clone(),
            projection_bytes,
            search_bytes: publication.search_artifact.clone(),
            content_hash,
            output_hash,
        })
    }
}
