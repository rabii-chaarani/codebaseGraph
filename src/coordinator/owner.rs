use super::client::CoordinatorApiConfig;
use super::dispatch::ExecutionDispatcher;
use super::join::JoinedThread;
use super::state::{CoordinatorControlPaths, CoordinatorState};
use crate::api::{RefreshCancellation, RefreshState};
use crate::storage::locks::CoordinatorLease;
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread;
mod endpoint;
mod lifecycle;
mod maintenance;
mod worker;
#[derive(Debug)]
pub(super) struct CoordinatorOwner {
    pub(super) stop: Arc<AtomicBool>,
    pub(super) thread: JoinedThread,
    pub(super) dispatcher: Arc<ExecutionDispatcher>,
    pub(super) refresh_cancel: RefreshCancellation,
}

pub(super) fn start_owner(
    control: CoordinatorControlPaths,
    lease: CoordinatorLease,
    config: CoordinatorApiConfig,
) -> Result<(CoordinatorState, CoordinatorOwner), String> {
    start_owner_with_probe(control, lease, config, |stage| {
        if let OwnerStartup::RefreshStarted(state) = stage {
            drop(state);
        }
    })
}

pub(super) enum OwnerStartup {
    BeforeRefresh,
    RefreshStarted(Option<Arc<RefreshState>>),
}

pub(super) fn start_owner_with_probe<P>(
    control: CoordinatorControlPaths,
    lease: CoordinatorLease,
    config: CoordinatorApiConfig,
    started: P,
) -> Result<(CoordinatorState, CoordinatorOwner), String>
where
    P: FnMut(OwnerStartup) + Send + 'static,
{
    let limits = crate::api::context::read_selected_install_config(&config.selector)?
        .and_then(|cfg| cfg.query_execution)
        .unwrap_or_default();
    let (listener, state) = endpoint::bind()?;
    endpoint::publish(&control, &state)?;
    let owner = spawn(
        listener,
        &state,
        control.state,
        lease,
        config,
        limits,
        started,
    )?;
    Ok((state, owner))
}
fn spawn(
    listener: TcpListener,
    state: &CoordinatorState,
    state_path: std::path::PathBuf,
    lease: CoordinatorLease,
    config: CoordinatorApiConfig,
    limits: crate::api::context::QueryExecution,
    started: impl FnMut(OwnerStartup) + Send + 'static,
) -> Result<CoordinatorOwner, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let refresh_cancel = RefreshCancellation::default();
    let dispatcher = Arc::new(ExecutionDispatcher::configured(limits));
    let worker = worker::Worker {
        listener,
        state: state.clone(),
        stop: Arc::clone(&stop),
        refresh_cancel: refresh_cancel.clone(),
        dispatcher: Arc::clone(&dispatcher),
    };
    let thread = thread::Builder::new()
        .name("codebase-graph-coordinator".to_string())
        .spawn(move || worker::run(worker, config, lease, state_path, started))
        .map_err(|error| format!("failed to start repository coordinator: {error}"))?;
    Ok(CoordinatorOwner {
        stop,
        thread: JoinedThread::new(Some(thread)),
        dispatcher,
        refresh_cancel,
    })
}
#[cfg(test)]
#[test]
fn listener_advertises_a_local_deadline_capable_owner() {
    let (listener, state) = endpoint::bind().unwrap();
    assert_eq!(state.endpoint, listener.local_addr().unwrap());
    assert!(state.endpoint.ip().is_loopback());
    assert!(state.supports_deadlines);
    assert_eq!(state.token.len(), 64);
}
