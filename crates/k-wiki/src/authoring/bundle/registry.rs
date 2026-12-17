use super::*;
impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub fn new(
        config: AuthoringConfig,
        validator: V,
        refresh_notifier: R,
    ) -> Result<Self, AuthoringError> {
        let repositories = resolve_repositories(config.repositories)?;
        let bundles = resolve_bundles(&repositories, config.bundles)?;
        Ok(Self {
            repositories,
            bundles: RwLock::new(bundles),
            validator,
            refresh_notifier,
        })
    }

    pub(super) fn repository(
        &self,
        repository_id: &str,
    ) -> Result<ResolvedRepositoryRoot, AuthoringError> {
        self.repositories
            .get(repository_id)
            .cloned()
            .ok_or_else(|| {
                AuthoringError::invalid_request(format!(
                    "repository `{repository_id}` is not configured"
                ))
            })
    }

    pub(super) fn bundle(&self, bundle_id: &str) -> Result<ResolvedBundleRoot, AuthoringError> {
        self.bundles
            .read()
            .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?
            .get(bundle_id)
            .cloned()
            .ok_or_else(|| AuthoringError::bundle_not_found(bundle_id))
    }
}
