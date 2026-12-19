use super::client::{monitor_route_with_probe, ClientInner, CoordinatorRoute, MonitorPhase};
use super::connections::ConnectionRegistry;
use super::dispatch::{ExecutionJob, MaintenanceExecutionPermit};
use super::join::{JoinState, JoinedThread};
use super::owner::{start_owner_with_probe, CoordinatorOwner, OwnerStartup};
use super::server::{
    handle_connection_dispatch, serve_owner_with_executor, INJECT_EXECUTOR_SPAWN_FAILURE,
};
use super::state::{
    coordinator_control_paths, coordinator_token, CoordinatorControlPaths, CoordinatorState,
};
use super::transport::{
    coordinator_request_receive_failure, read_frame, read_frame_until, receive_request,
    reply_is_safe_to_retry, reply_requires_route_refresh, write_frame, CoordinatorCommand,
    CoordinatorReply, CoordinatorRequest,
};
use super::{
    CoordinatorApiConfig, CoordinatorClient, ExecutionDispatcher, COORDINATOR_POLL_INTERVAL,
    COORDINATOR_PROTOCOL_VERSION, COORDINATOR_REQUEST_RECEIVE_FAILED, ELECTION_TIMEOUT,
};
use crate::api::context::RepositoryIdentity;
use crate::api::{
    ApiError, ExecutionContext, OperationInvocation, OperationResponse, RefreshCancellation,
    RefreshServiceConfig, RepoSelector,
};

use crate::storage::locks::{try_open_locked, LockMode};
use std::fs;
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod deadlines;
mod maintenance;
mod routing;
// Uses the actual ExecutionDispatcher, not a parallel scheduler occupancy flag.
mod joined_maintenance_driver;
mod refresh_owned_join;

fn test_client<F>(root: &Path, execute: F) -> CoordinatorClient
where
    F: Fn(&str, &OperationInvocation, ExecutionContext) -> Result<OperationResponse, ApiError>
        + Send
        + Sync
        + 'static,
{
    configured_client(root, ExecutionDispatcher::default(), execute)
}

fn configured_client<F>(
    root: &Path,
    dispatcher: ExecutionDispatcher,
    execute: F,
) -> CoordinatorClient
where
    F: Fn(&str, &OperationInvocation, ExecutionContext) -> Result<OperationResponse, ApiError>
        + Send
        + Sync
        + 'static,
{
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let state = test_state(listener.local_addr().unwrap());
    let stop = Arc::new(AtomicBool::new(false));
    let dispatcher = Arc::new(dispatcher);
    let server_state = state.clone();
    let server_stop = Arc::clone(&stop);
    let server_dispatcher = Arc::clone(&dispatcher);
    let server = thread::spawn(move || {
        serve_owner_with_executor(
            listener,
            &server_state,
            &server_stop,
            &server_dispatcher,
            |_, invocation| Ok((invocation, None)),
            move |operation_id, invocation, context, _| execute(operation_id, invocation, context),
        );
    });
    test_client_with_owner(root, state, stop, dispatcher, server)
}

type ExecutionGateState = Arc<(Mutex<bool>, Condvar)>;
type ExecutionGate = (
    std::sync::mpsc::SyncSender<()>,
    std::sync::mpsc::Receiver<()>,
    ExecutionGateState,
);

fn execution_gate() -> ExecutionGate {
    let (entered_tx, entered_rx) = std::sync::mpsc::sync_channel(1);
    (
        entered_tx,
        entered_rx,
        Arc::new((Mutex::new(false), Condvar::new())),
    )
}

fn wait_for_release(state: &ExecutionGateState) {
    let deadline = Instant::now() + Duration::from_secs(3);
    let (released, ready) = &**state;
    let mut released = released.lock().unwrap();
    while !*released {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let (next, timeout) = ready.wait_timeout(released, remaining).unwrap();
        released = next;
        if timeout.timed_out() {
            break;
        }
    }
}

struct ReleaseGuard(ExecutionGateState);

impl ReleaseGuard {
    fn release(&self) {
        let (released, ready) = &*self.0;
        *released.lock().unwrap() = true;
        ready.notify_all();
    }
}

impl Drop for ReleaseGuard {
    fn drop(&mut self) {
        self.release();
    }
}

fn test_client_with_state(root: &Path, state: CoordinatorState) -> CoordinatorClient {
    CoordinatorClient {
        inner: Arc::new(ClientInner {
            control: CoordinatorControlPaths {
                lock: root.join("coordinator.lock"),
                state: root.join("coordinator.json"),
                managed_initialization: None,
                direct_initialization: None,
            },
            api_config: direct_config(root),
            route: Mutex::new(CoordinatorRoute {
                state: Some(state),
                owner: None,
            }),
            monitor_stop: Arc::new(AtomicBool::new(true)),
            monitor: JoinedThread::new(None),
        }),
    }
}

fn test_client_with_owner(
    root: &Path,
    state: CoordinatorState,
    stop: Arc<AtomicBool>,
    dispatcher: Arc<ExecutionDispatcher>,
    server: JoinHandle<()>,
) -> CoordinatorClient {
    let mut client = test_client_with_state(root, state.clone());
    let owner = Arc::new(CoordinatorOwner {
        stop,
        thread: JoinedThread::new(Some(server)),
        dispatcher,
        refresh_cancel: RefreshCancellation::default(),
    });
    Arc::get_mut(&mut client.inner)
        .expect("test client has a unique inner")
        .route
        .get_mut()
        .unwrap()
        .owner = Some(owner);
    client
}

fn test_state(endpoint: SocketAddr) -> CoordinatorState {
    CoordinatorState {
        version: COORDINATOR_PROTOCOL_VERSION,
        endpoint,
        token: coordinator_token(endpoint),
        pid: std::process::id(),
        supports_deadlines: true,
        supports_read_budget: true,
    }
}

fn test_invocation() -> OperationInvocation {
    OperationInvocation {
        repo: RepoSelector::default(),
        arguments: serde_json::json!({}),
        output_format: crate::api::OutputFormat::Typed,
    }
}

fn test_response(operation_id: &str, invocation: &OperationInvocation) -> OperationResponse {
    OperationResponse::from_payload(
        operation_id,
        invocation.output_format,
        serde_json::json!({"ok": true}),
    )
}

fn direct_config(root: &Path) -> CoordinatorApiConfig {
    let selector = RepoSelector {
        repo_root: Some(root.to_path_buf()),
        config_path: None,
        db_path: Some(root.join("graph.ldb")),
        manifest_path: Some(root.join("manifest.json")),
    };
    CoordinatorApiConfig::new(selector, None)
}

fn temp_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "codebase-graph-coordinator-{label}-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn maintenance_test_job() -> ExecutionJob {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (_server, _) = listener.accept().unwrap();
    let registry = Arc::new(ConnectionRegistry::default());
    let connection = registry.register(&stream).unwrap();
    ExecutionJob {
        operation_id: "health".into(),
        invocation: test_invocation(),
        context: ExecutionContext::with_timeout(Instant::now(), Duration::from_secs(60)),
        legacy_confirmation: None,
        stream,
        _connection: connection,
    }
}
