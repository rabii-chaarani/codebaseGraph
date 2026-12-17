use super::*;
impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub fn populate_page(
        &self,
        request: PopulatePageRequest,
    ) -> Result<PopulatePageResult, AuthoringError> {
        let bundle = self.bundle(&request.bundle_id)?;
        let resolved = resolve_page_target(&bundle.root_path, &request.page_path)?;
        let existing = existing::read(&resolved, &request)?;
        let parsed = parse_document(&existing)?;
        let content = render_document(
            &frontmatter::serialize_frontmatter(request.frontmatter, parsed.frontmatter)?,
            &request.body_markdown,
        )?;
        let content_hash = self.publish_page(
            &bundle,
            &resolved,
            &content,
            RefreshOperation::PagePopulated,
        )?;
        Ok(PopulatePageResult {
            bundle_id: bundle.id,
            source_path: resolved.display_path,
            content_hash,
        })
    }
}
