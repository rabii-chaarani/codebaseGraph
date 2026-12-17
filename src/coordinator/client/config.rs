use super::*;
impl CoordinatorApiConfig {
    pub(crate) fn new(selector: RepoSelector, refresh: Option<RefreshServiceConfig>) -> Self {
        Self {
            selector,
            refresh,
            identity: None,
        }
    }

    pub(in crate::coordinator) fn build_api(
        &self,
        cancellation: RefreshCancellation,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<Arc<ExecutionDispatcher>>,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> (CodebaseGraphApi, Option<RefreshRuntime>) {
        CodebaseGraphApi::for_coordinator_owner_with_maintenance(
            self.selector.clone(),
            self.refresh,
            cancellation,
            maintenance,
            unavailable,
        )
    }
}
