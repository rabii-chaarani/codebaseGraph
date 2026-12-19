use super::*;
impl CodebaseGraphApi<ApiCore> {
    #[cfg(test)]
    pub(crate) fn for_coordinator_owner(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
        cancellation: RefreshCancellation,
    ) -> (Self, Option<RefreshRuntime>) {
        Self::for_coordinator_owner_with_maintenance(selector, refresh, cancellation, None, None)
    }

    pub(crate) fn for_coordinator_owner_with_maintenance(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
        cancellation: RefreshCancellation,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<
                std::sync::Arc<crate::coordinator::ExecutionDispatcher>,
            >,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> (Self, Option<RefreshRuntime>) {
        let runtime = refresh.map(|config| {
            start_refresh_service_with_maintenance(
                selector,
                config,
                cancellation,
                maintenance.clone(),
            )
        });
        let state = runtime.as_ref().map(RefreshRuntime::state);
        (
            Self {
                core: ApiCore::for_coordinator_with_maintenance(state, maintenance, unavailable),
            },
            runtime,
        )
    }

    pub(crate) fn watch_repository(
        &self,
        request: &MaterializationRequest,
        config: RefreshWatchConfig,
        observer: &mut impl RefreshWatchObserver,
    ) -> Result<(), ApiError> {
        let runtime = crate::api::context::resolve_runtime(&request.repo)
            .map_err(|error| ApiError::new("runtime_resolution_failed", error))?;
        runtime
            .require_graph_write()
            .map_err(|message| ApiError::new("legacy_storage_requires_reinstall", message))?;
        // The runtime above is only used for the write-safety check. It may
        // hold a read lease for the current generation or Direct destination;
        // the watch path resolves its own runtime and must not wait on this
        // outer lease while refreshing or publishing.
        drop(runtime);
        let mut after_attempt = |identity: &crate::api::context::RepositoryIdentity| {
            self.core.after_manual_watch_attempt(identity)
        };
        run_refresh_watch(request, config, observer, &mut after_attempt)
            .map_err(|error| ApiError::new("refresh_watch_failed", error))
    }
}
