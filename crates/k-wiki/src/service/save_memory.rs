use super::*;
impl LocalWikiService {
    pub(super) fn save_memory(
        &self,
        request: &TransitionMemoryRequest,
        concept: &crate::model::Concept,
        extensions: BTreeMap<String, yaml_serde::Value>,
    ) -> Result<(), WikiApiError> {
        let source_path = self
            .bundle_root_for_id(&request.bundle_id)?
            .join(&concept.source_path);
        let expected_content_hash = fs::read(&source_path)
            .map(|content| content_hash(&content))
            .map_err(|_| WikiApiError::new("memory_not_found", "memory source was not found"))?;
        self.authoring()?
            .populate_page(PopulatePageRequest {
                bundle_id: request.bundle_id.clone(),
                page_path: concept.source_path.clone(),
                frontmatter: memory_frontmatter(concept, extensions),
                body_markdown: concept.body_markdown.clone(),
                expected_content_hash: Some(expected_content_hash),
            })
            .map_err(authoring_error)?;
        Ok(())
    }
}
