mod finalization;
mod runtime;
mod spawn;

use spawn::spawn_refresh_task;

use super::config::RefreshServiceConfig;
use super::state::RefreshCancellation;
use super::state::RefreshMaintenance;
use super::state::RefreshState;
use super::supervisor::run_refresh_service;
use crate::api::contracts::RepoSelector;
use std::sync::Arc;
use std::thread;

/// The serving thread owns this value; the refresh worker captures only state.
#[derive(Debug)]
pub(crate) struct RefreshRuntime {
    state: Arc<RefreshState>,
    thread: Option<thread::JoinHandle<()>>,
}

enum RefreshTerminal {
    Stopped,
    Disabled(String),
    Failed(String),
}

// First local in the worker, last to dispose. A panic during payload destruction
// cannot leave task_alive true or replace a real failure with ordinary stopped.
struct RefreshExitFinalizer<'a> {
    state: &'a RefreshState,
    terminal: Option<RefreshTerminal>,
}

#[cfg(test)]
thread_local! {
    pub(super) static INJECT_REFRESH_SPAWN_FAILURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) fn start_refresh_service(
    selector: RepoSelector,
    config: RefreshServiceConfig,
    cancellation: RefreshCancellation,
) -> RefreshRuntime {
    start_refresh_service_with_maintenance(selector, config, cancellation, None)
}

pub(crate) fn start_refresh_service_with_maintenance(
    selector: RepoSelector,
    config: RefreshServiceConfig,
    cancellation: RefreshCancellation,
    maintenance: Option<RefreshMaintenance>,
) -> RefreshRuntime {
    let state = Arc::new(RefreshState::with_cancellation(
        config,
        cancellation,
        maintenance,
    ));
    spawn_refresh_task(state, move |state| {
        run_refresh_service(selector, config, state)
    })
}

#[cfg(test)]
#[path = "tests/owned.rs"]
mod tests;
