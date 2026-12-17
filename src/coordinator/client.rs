use super::dispatch::ExecutionDispatcher;
use super::join::JoinedThread;
use super::owner::{start_owner, CoordinatorOwner};
use super::state::{
    coordinator_control_paths, read_coordinator_state, CoordinatorControlPaths, CoordinatorState,
};
use super::transport::{
    coordinator_protocol_error, ping_state, ping_state_with_context, reply_is_safe_to_retry,
    reply_requires_route_refresh, send_to_state, CoordinatorCommand, CoordinatorReply,
};
use super::{COMMAND_RETRY_TIMEOUT, COORDINATOR_POLL_INTERVAL, ELECTION_TIMEOUT, MONITOR_INTERVAL};
use crate::api::context::{bind_repo_selector, RepositoryIdentity};
use crate::api::{
    ApiError, CodebaseGraphApi, ExecutionContext, OperationInvocation, OperationResponse,
    RefreshCancellation, RefreshRuntime, RefreshServiceConfig, RepoSelector,
};
use crate::storage::locks::{try_open_locked, LockMode};
#[cfg(test)]
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread;
use std::time::Instant;

#[derive(Clone, Debug)]
pub(crate) struct CoordinatorApiConfig {
    pub(super) selector: RepoSelector,
    pub(super) refresh: Option<RefreshServiceConfig>,
    pub(super) identity: Option<RepositoryIdentity>,
}

mod config;
mod observation;
mod send;
#[derive(Clone, Debug)]
pub(crate) struct CoordinatorClient {
    pub(super) inner: Arc<ClientInner>,
}

#[derive(Debug)]
pub(super) struct ClientInner {
    pub(super) control: CoordinatorControlPaths,
    pub(super) api_config: CoordinatorApiConfig,
    pub(super) route: Mutex<CoordinatorRoute>,
    pub(super) monitor_stop: Arc<AtomicBool>,
    pub(super) monitor: JoinedThread,
}

impl Drop for ClientInner {
    fn drop(&mut self) {
        self.monitor_stop.store(true, Ordering::Release);
        // The final strong reference may be released by this monitor itself.
        // That case returns to monitor_route's immediate post-drop exit tail.
        // External callers always join; no shared mutex spans the wait.
        self.monitor.join();
    }
}

#[derive(Debug, Default)]
pub(super) struct CoordinatorRoute {
    pub(super) state: Option<CoordinatorState>,
    pub(super) owner: Option<Arc<CoordinatorOwner>>,
}

mod invocation;
mod monitor;
mod recovery;
mod retry;
mod shutdown;
mod startup;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use monitor::{monitor_route_with_probe, MonitorPhase};
mod budget;
mod election;
mod follower;
mod initialization;
mod leader;
mod route;
#[cfg(test)]
#[test]
fn expired_election_reports_the_caller_deadline() {
    let now = Instant::now();
    let context = ExecutionContext::with_timeout(now, std::time::Duration::ZERO);
    let error = budget::timeout(context, std::path::Path::new("route"));
    assert_eq!(error.code, ExecutionContext::expired_error().code);
}
#[cfg(test)]
#[test]
fn an_unreachable_monitor_exits_before_sleep() {
    let weak = Weak::<ClientInner>::new();
    assert!(monitor::finished(&weak, &AtomicBool::new(false)));
}
