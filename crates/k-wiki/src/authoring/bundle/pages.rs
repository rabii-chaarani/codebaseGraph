use super::*;
impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub fn create_page(
        &self,
        request: CreatePageRequest,
    ) -> Result<CreatePageResult, AuthoringError> {
        let bundle = self.bundle(&request.bundle_id)?;
        let resolved = resolve_page_target(&bundle.root_path, &request.page_path)?;
        if resolved.absolute_path.exists() {
            return Err(AuthoringError::concept_exists(&resolved.display_path));
        }
        let content = content::new_page(request, &resolved)?;
        let content_hash =
            self.publish_page(&bundle, &resolved, &content, RefreshOperation::PageCreated)?;
        Ok(CreatePageResult {
            bundle_id: bundle.id,
            source_path: resolved.display_path,
            content_hash,
        })
    }
    pub(super) fn publish_page(
        &self,
        bundle: &ResolvedBundleRoot,
        resolved: &ResolvedPageTarget,
        content: &str,
        operation: RefreshOperation,
    ) -> Result<String, AuthoringError> {
        self.validator.validate(ValidationTarget {
            kind: ValidationTargetKind::ConceptPage,
            bundle_id: &bundle.id,
            source_path: &resolved.display_path,
            content,
        })?;

        let hash = write_atomically(&resolved.absolute_path, content)?;
        self.refresh_notifier.notify(&RefreshEvent {
            operation,
            bundle_id: bundle.id.clone(),
            source_path: resolved.display_path.clone(),
        });

        Ok(hash)
    }
}
