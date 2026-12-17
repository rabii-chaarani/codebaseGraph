use super::*;
impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub fn create_bundle(
        &self,
        request: CreateBundleRequest,
    ) -> Result<CreateBundleResult, AuthoringError> {
        let repository = self.repository(&request.repository_id)?;
        self.check_bundle(&request)?;
        let bundle_path = normalize_directory_path(&request.bundle_path)?;
        let target_root = resolve_path_within_root(&repository.root_path, &bundle_path, false)?;
        if target_root.exists() {
            return Err(AuthoringError::bundle_exists(&bundle_path));
        }

        let hash = self.write_index(&request, &target_root, &bundle_path)?;
        self.register(&request, &target_root, &bundle_path)?;
        self.refresh_notifier.notify(&RefreshEvent {
            operation: RefreshOperation::BundleCreated,
            bundle_id: request.bundle_id.clone(),
            source_path: "index.md".into(),
        });

        Ok(CreateBundleResult {
            bundle_id: request.bundle_id,
            repository_id: request.repository_id,
            bundle_path,
            index_path: "index.md".into(),
            content_hash: hash,
        })
    }
}
