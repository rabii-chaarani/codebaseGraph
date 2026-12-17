use super::attempt::*;
use super::*;
pub(in crate::api::core) fn transient_maintenance(
    request: &OperationRequest,
    trigger: crate::storage::maintenance::collection::scheduler::Trigger,
    confirmation: bool,
) -> Option<crate::storage::maintenance::MaintenanceProjection> {
    let selector = request.repo_selector()?;
    let identity = crate::api::context::RepositoryIdentity::capture(selector).ok()?;

    let memory = match crate::storage::maintenance::collection::budget::CleanupMemory::new(
        crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES,
    ) {
        Ok(memory) => memory,
        Err(_) => return unavailable(),
    };
    let target = match identity.maintenance_target(&memory) {
        Ok(target) => target,
        Err(_) => return unavailable(),
    };
    let dispatcher = Arc::new(crate::coordinator::ExecutionDispatcher::default());
    match crate::storage::maintenance::start_controller(target, memory, dispatcher, false) {
        Ok((mut runtime, maintenance)) => {
            let bound = attempt(&maintenance, trigger, confirmation);
            runtime.stop_and_join();
            Some(project(maintenance.projection(), bound))
        }
        Err(error) => Some(crate::storage::maintenance::MaintenanceProjection::unavailable(error)),
    }
}
fn unavailable() -> Option<crate::storage::maintenance::MaintenanceProjection> {
    Some(
        crate::storage::maintenance::MaintenanceProjection::unavailable(
            crate::storage::maintenance::collection::scheduler::DriverError::ResourceLimit,
        ),
    )
}
