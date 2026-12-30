use super::*;
impl ApiCore {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub(crate) fn for_coordinator(refresh: Option<Arc<RefreshState>>) -> Self {
        Self::for_coordinator_with_maintenance(refresh, None, None)
    }

    pub(crate) fn for_coordinator_with_maintenance(
        refresh: Option<Arc<RefreshState>>,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<
                Arc<crate::coordinator::ExecutionDispatcher>,
            >,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> Self {
        Self {
            refresh,
            maintenance,
            maintenance_unavailable: unavailable,
        }
    }
}
