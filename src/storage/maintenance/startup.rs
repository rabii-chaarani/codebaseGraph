use super::{
    client::MaintenanceClient, controller::MaintenanceController, observer::MaintenanceObserver,
    target::AccountedMaintenanceTarget,
};
use crate::storage::maintenance::collection::{
    budget::CleanupMemory,
    scheduler::{DriverError, MaintenanceAdmission, MaintenanceRuntime},
};

mod binding;
use binding::StartupBinding;

pub(crate) fn start_controller<A: MaintenanceAdmission + Clone>(
    target: AccountedMaintenanceTarget,
    memory: CleanupMemory,
    admission: A,
    confirmation: bool,
) -> Result<(MaintenanceRuntime<A>, MaintenanceClient<A>), DriverError> {
    let binding = StartupBinding::observe(&target, &memory, confirmation);
    let observer = MaintenanceObserver::new(&memory).map_err(|_| DriverError::ResourceLimit)?;
    let worker_target = AccountedMaintenanceTarget::copy_from(target.target(), &memory)
        .map_err(|_| DriverError::ResourceLimit)?;
    let target = target
        .into_shared(&memory)
        .map_err(|_| DriverError::ResourceLimit)?;
    let worker_observer = observer.clone();
    let worker_admission = admission.clone();
    let factory = move |_: &CleanupMemory| {
        Ok(MaintenanceController::new(
            worker_target,
            worker_observer,
            worker_admission,
        ))
    };
    let runtime = binding.start(memory.clone(), admission, factory)?;
    let client = MaintenanceClient::new(runtime.handle(), observer, memory, target);
    Ok((runtime, client))
}
