use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::storage::maintenance::collection::budget;

use super::super::shared::Shared;
use super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver};
use super::exit::{fail, WorkerExit};
use super::run;

pub(super) fn execute<A, D, F>(worker: &Shared<A>, factory: Box<F>)
where
    A: MaintenanceAdmission,
    D: MaintenanceDriver,
    F: FnOnce(&budget::CleanupMemory) -> Result<D, DriverError>,
{
    // Declared first so driver, work and caught payloads are disposed first.
    let _exit = WorkerExit {
        mailbox: &worker.mailbox,
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
        match prepare_driver_boxed(factory, &worker.memory) {
            Ok(mut driver) => execute_driver(worker, &mut *driver),
            Err(error) => fail(&worker.mailbox, error),
        }
    }));
    if result.is_err() {
        fail(&worker.mailbox, DriverError::Panicked);
    }
    drop(result);
}

fn execute_driver<A: MaintenanceAdmission, D: MaintenanceDriver>(
    worker: &Shared<A>,
    driver: &mut D,
) {
    let execution = catch_unwind(AssertUnwindSafe(|| {
        run::driver_loop(worker, driver);
    }));
    if execution.is_err() {
        fail(&worker.mailbox, DriverError::Panicked);
    }
    // Dispose the caught execution payload before destroying the driver.
    drop(execution);
}

/// The startup reservation already includes the exact D heap layout. Keep
/// construction on a separate frame so D is not copied above every work call.
#[inline(never)]
fn prepare_driver_boxed<D, F>(
    factory: Box<F>,
    memory: &budget::CleanupMemory,
) -> Result<Box<D>, DriverError>
where
    D: MaintenanceDriver,
    F: FnOnce(&budget::CleanupMemory) -> Result<D, DriverError>,
{
    factory(memory).map(Box::new)
}
