use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::shared::Shared;
use super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver};
use super::execute::execute;

use super::THREAD_STACK;

#[cfg(test)]
thread_local! {
    pub(in crate::storage::maintenance::collection::scheduler) static INJECT_SPAWN_FAILURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn spawn<F: FnOnce() + Send + 'static>(body: F) -> std::io::Result<JoinHandle<()>> {
    #[cfg(test)]
    if INJECT_SPAWN_FAILURE.with(|flag| flag.replace(false)) {
        // Exercise the same closure-disposal ownership as Builder::spawn's Err.
        drop(body);
        return Err(std::io::Error::other("fixture thread creation failure"));
    }
    thread::Builder::new().stack_size(THREAD_STACK).spawn(body)
}

pub(in crate::storage::maintenance::collection::scheduler) fn start_driver<A, D, F>(
    shared: &Arc<Shared<A>>,
    factory: F,
) -> std::io::Result<JoinHandle<()>>
where
    A: MaintenanceAdmission,
    D: MaintenanceDriver,
    F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
{
    let worker = Arc::clone(shared);
    let factory = Box::new(factory);
    spawn(move || execute(&worker, factory))
}
