use super::client::CoordinatorApiConfig;
use super::dispatch::ExecutionDispatcher;
use super::join::JoinedThread;
use super::server::serve_owner;
use super::state::{
    coordinator_token, remove_owned_state, restrict_state_permissions, CoordinatorControlPaths,
    CoordinatorState,
};
use super::COORDINATOR_PROTOCOL_VERSION;
use crate::api::{RefreshCancellation, RefreshRuntime, RefreshState};
use crate::storage::atomic::write_json_atomically;
use crate::storage::locks::CoordinatorLease;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

#[derive(Debug)]
pub(super) struct CoordinatorOwner {
    pub(super) stop: Arc<AtomicBool>,
    pub(super) thread: JoinedThread,
    pub(super) dispatcher: Arc<ExecutionDispatcher>,
    pub(super) refresh_cancel: RefreshCancellation,
}

impl Drop for CoordinatorOwner {
    fn drop(&mut self) {
        self.stop_and_drain();
    }
}
impl CoordinatorOwner {
    pub(super) fn is_running(&self) -> bool {
        self.thread.is_running()
    }
    pub(super) fn stop_and_drain(&self) {
        self.stop.store(true, Ordering::Release);
        self.refresh_cancel.request_stop();
        self.dispatcher.stop_admission();
        assert!(
            self.thread.join(),
            "coordinator owner cannot drain its own serving thread"
        );
    }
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
    mut started: P,
) -> Result<(CoordinatorState, CoordinatorOwner), String>
where
    P: FnMut(OwnerStartup) + Send + 'static,
{
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("failed to bind repository coordinator: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure repository coordinator: {error}"))?;
    let endpoint = listener
        .local_addr()
        .map_err(|error| format!("failed to inspect repository coordinator address: {error}"))?;
    let state = CoordinatorState {
        version: COORDINATOR_PROTOCOL_VERSION,
        endpoint,
        token: coordinator_token(endpoint),
        pid: std::process::id(),
        supports_deadlines: true,
    };
    write_json_atomically(&control.state, &state).map_err(|error| error.to_string())?;
    restrict_state_permissions(&control.state)?;

    let stop = Arc::new(AtomicBool::new(false));
    let server_stop = Arc::clone(&stop);
    let refresh_cancel = RefreshCancellation::default();
    let server_refresh_cancel = refresh_cancel.clone();
    let server_state = state.clone();
    let state_path = control.state.clone();
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    let server_dispatcher = Arc::clone(&dispatcher);
    let thread = thread::Builder::new()
        .name("codebase-graph-coordinator".to_string())
        .spawn(move || {
            started(OwnerStartup::BeforeRefresh);
            let maintenance = (|| {
                let memory = crate::storage::maintenance::collection::budget::CleanupMemory::new(
                    crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES,
                )
                .map_err(|_| crate::storage::maintenance::collection::scheduler::DriverError::ResourceLimit)?;
                let target = config
                    .identity
                    .as_ref()
                    .expect("captured coordinator identity")
                    .maintenance_target(&memory)
                    .map_err(|_| {
                        crate::storage::maintenance::collection::scheduler::DriverError::ResourceLimit
                    })?;
                crate::storage::maintenance::start_controller(
                    target,
                    memory,
                    Arc::clone(&server_dispatcher),
                    false,
                )
            })();
            let (mut maintenance_runtime, maintenance_client, maintenance_error) = match maintenance
            {
                Ok((runtime, client)) => (Some(runtime), Some(client), None),
                Err(error) => (None, None, Some(error)),
            };
            let (api, mut refresh_runtime) =
                config.build_api(server_refresh_cancel, maintenance_client, maintenance_error);
            started(OwnerStartup::RefreshStarted(
                refresh_runtime.as_ref().map(RefreshRuntime::state),
            ));
            let identity = config
                .identity
                .as_ref()
                .expect("coordinator identity is captured before owner startup")
                .clone();
            let owner_selector = config.selector.clone();
            serve_owner(
                listener,
                &api,
                &owner_selector,
                &identity,
                &server_state,
                &server_stop,
                &server_dispatcher,
            );
            if let Some(runtime) = maintenance_runtime.as_ref() {
                runtime.request_stop();
            }
            if let Some(runtime) = refresh_runtime.as_mut() {
                runtime.stop_and_join();
            }
            if let Some(runtime) = maintenance_runtime.as_mut() {
                runtime.stop_and_join();
            }
            remove_owned_state(&state_path, &server_state.token);
            drop(lease);
        })
        .map_err(|error| format!("failed to start repository coordinator: {error}"))?;
    Ok((
        state,
        CoordinatorOwner {
            stop,
            thread: JoinedThread::new(Some(thread)),
            dispatcher,
            refresh_cancel,
        },
    ))
}
