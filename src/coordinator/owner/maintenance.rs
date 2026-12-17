use super::*;
use crate::storage::maintenance::{
    collection::scheduler::{DriverError, MaintenanceRuntime},
    MaintenanceClient,
};
pub(super) type Runtime = MaintenanceRuntime<Arc<ExecutionDispatcher>>;
pub(super) fn start(
    config: &CoordinatorApiConfig,
    server_dispatcher: &Arc<ExecutionDispatcher>,
) -> Result<(Runtime, MaintenanceClient<Arc<ExecutionDispatcher>>), DriverError> {
    let memory = crate::storage::maintenance::collection::budget::CleanupMemory::new(
        crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES,
    )
    .map_err(|_| DriverError::ResourceLimit)?;
    let target = config
        .captured_identity()
        .maintenance_target(&memory)
        .map_err(|_| DriverError::ResourceLimit)?;
    crate::storage::maintenance::start_controller(
        target,
        memory,
        Arc::clone(server_dispatcher),
        false,
    )
}
