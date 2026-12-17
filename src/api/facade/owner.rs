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
        run_refresh_watch(request, config, observer)
            .map_err(|error| ApiError::new("refresh_watch_failed", error))
    }
}
