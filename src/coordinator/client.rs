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

impl CoordinatorApiConfig {
    pub(crate) fn new(selector: RepoSelector, refresh: Option<RefreshServiceConfig>) -> Self {
        Self {
            selector,
            refresh,
            identity: None,
        }
    }

    pub(super) fn build_api(
        &self,
        cancellation: RefreshCancellation,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<Arc<ExecutionDispatcher>>,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> (CodebaseGraphApi, Option<RefreshRuntime>) {
        CodebaseGraphApi::for_coordinator_owner_with_maintenance(
            self.selector.clone(),
            self.refresh,
            cancellation,
            maintenance,
            unavailable,
        )
    }
}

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

impl CoordinatorClient {
    pub(crate) fn connect_or_start(mut config: CoordinatorApiConfig) -> Result<Self, String> {
        config.selector = bind_repo_selector(&config.selector)?;
        config.identity = Some(RepositoryIdentity::capture(&config.selector)?);
        let control = coordinator_control_paths(&config.selector)?;
        let client = Self {
            inner: Arc::new(ClientInner {
                control,
                api_config: config,
                route: Mutex::new(CoordinatorRoute::default()),
                monitor_stop: Arc::new(AtomicBool::new(false)),
                monitor: JoinedThread::new(None),
            }),
        };
        client.refresh_route()?;
        client.start_monitor()?;
        Ok(client)
    }

    fn start_monitor(&self) -> Result<(), String> {
        let weak = Arc::downgrade(&self.inner);
        let stop = Arc::clone(&self.inner.monitor_stop);
        let monitor = thread::Builder::new()
            .name("codebase-graph-coordinator-monitor".to_string())
            .spawn(move || monitor_route(weak, stop))
            .map_err(|error| format!("failed to start coordinator monitor: {error}"))?;
        self.inner.monitor.install(monitor);
        Ok(())
    }

    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.execute_invocation_with_context(operation_id, invocation, ExecutionContext::default())
    }

    pub(crate) fn execute_invocation_with_context(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        context: ExecutionContext,
    ) -> Result<OperationResponse, ApiError> {
        let command = CoordinatorCommand::Execute {
            operation_id: operation_id.to_string(),
            invocation: invocation.clone(),
        };
        let reply = self.send_command_with_recovery(&command, context)?;
        match reply {
            CoordinatorReply::Success(response) => Ok(response),
            CoordinatorReply::Failure(error) => Err(error),
            CoordinatorReply::Pong => Err(coordinator_protocol_error(
                "coordinator returned pong for an operation request",
            )),
        }
    }

    fn send_command(
        &self,
        command: &CoordinatorCommand,
        context: ExecutionContext,
    ) -> Result<CoordinatorReply, ApiError> {
        let state = self.lock_route(context)?.state.clone().ok_or_else(|| {
            ApiError::new(
                "coordinator_unavailable",
                "repository coordinator route is unavailable",
            )
            .retryable(true)
        })?;
        if context.deadline.is_some() && !state.supports_deadlines {
            return Err(ApiError::new(
                "coordinator_deadline_unsupported",
                "the repository coordinator owner does not support bounded graph execution",
            ));
        }
        send_to_state(&state, command, context)
    }

    fn send_command_with_recovery(
        &self,
        command: &CoordinatorCommand,
        context: ExecutionContext,
    ) -> Result<CoordinatorReply, ApiError> {
        let deadline = context
            .deadline
            .unwrap_or_else(|| Instant::now() + COMMAND_RETRY_TIMEOUT);
        loop {
            context.remaining()?;
            match self.send_command(command, context) {
                Ok(reply) if reply_is_safe_to_retry(&reply) => {
                    if Instant::now() >= deadline {
                        return Err(if context.deadline.is_some() {
                            ExecutionContext::expired_error()
                        } else {
                            ApiError::new(
                                "coordinator_unavailable",
                                format!("repository coordinator kept rejecting the request before dispatch: {reply:?}"),
                            )
                            .retryable(true)
                        });
                    }
                    thread::sleep(
                        COORDINATOR_POLL_INTERVAL
                            .min(deadline.saturating_duration_since(Instant::now())),
                    );
                }
                Ok(reply) if reply_requires_route_refresh(&reply) => {
                    if Instant::now() >= deadline {
                        return Err(if context.deadline.is_some() {
                            ExecutionContext::expired_error()
                        } else {
                            ApiError::new(
                                "coordinator_unavailable",
                                format!("repository coordinator route stayed stale: {reply:?}"),
                            )
                            .retryable(true)
                        });
                    }
                    if context.deadline.is_some() {
                        return Err(ApiError::new(
                            "coordinator_route_stale",
                            "repository coordinator rejected the request; route recovery continues in the background",
                        )
                        .retryable(true));
                    }
                    self.refresh_route_with_context(context)?;
                }
                Ok(reply) => return Ok(reply),
                // A transport failure after connect or request transmission is
                // ambiguous: the owner may already be executing the request.
                // Never replay an operation without an explicit pre-dispatch reply.
                Err(error) => return Err(error),
            }
        }
    }

    /// Returns the local executor state, or `None` when this process is a follower
    /// or cannot take a nonblocking route snapshot.
    pub(crate) fn active_operation(&self) -> Option<bool> {
        self.inner
            .route
            .try_lock()
            .ok()
            .and_then(|route| route.owner.as_ref().map(|owner| owner.dispatcher.active()))
    }

    pub(crate) fn drain_owned_operation(&self) {
        self.inner.monitor_stop.store(true, Ordering::Release);
        assert!(
            self.inner.monitor.join(),
            "an external monitor drain cannot join itself"
        );
        let owner = loop {
            match self.inner.route.try_lock() {
                Ok(route) => break route.owner.clone(),
                Err(std::sync::TryLockError::Poisoned(error)) => {
                    break error.into_inner().owner.clone()
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    thread::sleep(COORDINATOR_POLL_INTERVAL)
                }
            }
        };
        if let Some(owner) = owner {
            owner.stop_and_drain();
        }
    }

    #[cfg(test)]
    pub(super) fn is_owner(&self) -> bool {
        self.inner
            .route
            .lock()
            .map(|route| route.owner.is_some())
            .unwrap_or(false)
    }

    #[cfg(test)]
    pub(super) fn endpoint(&self) -> Option<SocketAddr> {
        self.inner
            .route
            .lock()
            .ok()
            .and_then(|route| route.state.as_ref().map(|state| state.endpoint))
    }

    #[cfg(test)]
    pub(super) fn ping(&self) -> Result<(), String> {
        match self
            .send_command_with_recovery(&CoordinatorCommand::Ping, ExecutionContext::default())
            .map_err(|error| error.message)?
        {
            CoordinatorReply::Pong => Ok(()),
            reply => Err(format!(
                "repository coordinator returned a non-pong reply: {reply:?}"
            )),
        }
    }
}

fn monitor_route(weak: Weak<ClientInner>, stop: Arc<AtomicBool>) {
    monitor_route_with_probe(weak, stop, |_| {});
}

pub(super) enum MonitorPhase {
    BeforeWait,
    Observed,
}
pub(super) fn monitor_route_with_probe<P: FnMut(MonitorPhase)>(
    weak: Weak<ClientInner>,
    stop: Arc<AtomicBool>,
    mut probe: P,
) {
    loop {
        if stop.load(Ordering::Acquire) || weak.strong_count() == 0 {
            return;
        }
        probe(MonitorPhase::BeforeWait);
        thread::sleep(MONITOR_INTERVAL);
        {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            if stop.load(Ordering::Acquire) {
                return;
            }
            let (state, owner) = inner
                .route
                .lock()
                .ok()
                .map(|route| (route.state.clone(), route.owner.clone()))
                .unwrap_or((None, None));
            let reachable = match owner {
                Some(owner) => owner.is_running(),
                None => state
                    .as_ref()
                    .is_some_and(|state| ping_state(state).is_ok()),
            };
            if !reachable {
                let client = CoordinatorClient {
                    inner: Arc::clone(&inner),
                };
                let _ = client.refresh_route();
            }
            probe(MonitorPhase::Observed);
        } // All iteration strong references, including a temporary client, end.
          // A final self-drop can set stop during that destruction. Check the
          // independent token/Weak only AFTER it, before another sleep or work.
        if stop.load(Ordering::Acquire) || weak.strong_count() == 0 {
            return;
        }
    }
}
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
