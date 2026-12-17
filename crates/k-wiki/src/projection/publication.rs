use super::*;
impl ProjectionStore {
    pub fn publish(&self, request: PublishRequest) -> Result<PublishOutcome, ProjectionStoreError> {
        self.ensure_layout()?;

        let current = self.load_manifest()?;
        let diagnostics_bytes = stable_json_bytes(&request.diagnostics)?;
        let hash = hex_digest(&diagnostics_bytes);
        let prepared = prepare(&request)?;
        let cache_status = cache_status(&prepared, current.as_ref());
        if is_full_cache_hit(&request, current.as_ref(), &prepared, &hash) {
            return Ok(PublishOutcome {
                cache_status: CacheStatus::Hit,
                manifest: current.expect("cache hit requires an existing manifest"),
                published: false,
            });
        }

        self.publish_prepared(
            StageWriteContext {
                request: &request,
                current_manifest: current.as_ref(),
                prepared_bundles: &prepared,
                generation_pointer: pointer(&request.token),
                diagnostics_bytes,
                diagnostics_hash: hash,
            },
            cache_status,
        )
    }
    fn publish_prepared(
        &self,
        context: StageWriteContext,
        cache_status: CacheStatus,
    ) -> Result<PublishOutcome, ProjectionStoreError> {
        let request = context.request;
        let manifest = self.stage_generation(context)?;
        self.activate(request, &manifest)?;
        Ok(PublishOutcome {
            cache_status,
            manifest,
            published: true,
        })
    }
}
fn prepare(request: &PublishRequest) -> Result<Vec<PreparedBundle>, ProjectionStoreError> {
    request
        .bundles
        .iter()
        .map(PreparedBundle::from_publication)
        .collect()
}
