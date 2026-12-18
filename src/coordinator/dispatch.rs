use super::connections::ConnectionPermit;
use crate::api::context::QueryExecution;
use crate::api::{ExecutionContext, OperationInvocation};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Debug)]
pub(super) struct ExecutionJob {
    pub(super) operation_id: String,
    pub(super) invocation: OperationInvocation,
    pub(super) context: ExecutionContext,
    pub(super) legacy_confirmation: Option<bool>,
    pub(super) stream: TcpStream,
    pub(super) _connection: ConnectionPermit,
}

#[derive(Debug, Default)]
pub(super) struct ExecutionDispatchState {
    waiting: VecDeque<Entry>,
    runnable: VecDeque<Entry>,
    bytes: usize,
    active: usize,
    exclusive: bool,
    stopping: bool,
}

#[derive(Debug)]
struct Entry {
    job: ExecutionJob,
    bytes: usize,
    queued: Instant,
}

#[derive(Debug)]
pub(crate) struct ExecutionDispatcher {
    state: Mutex<ExecutionDispatchState>,
    ready: Condvar,
    active_snapshot: AtomicBool,
    pub(super) limits: QueryExecution,
    pub(super) pool: Arc<crate::api::graph_read::session::ReadPool>,
}

impl Default for ExecutionDispatcher {
    fn default() -> Self {
        Self::configured(QueryExecution {
            max_concurrent_reads: 1,
            max_queued_requests: 0,
            ..Default::default()
        })
    }
}

impl ExecutionDispatcher {
    pub(super) fn configured(limits: QueryExecution) -> Self {
        Self {
            state: Mutex::default(),
            ready: Condvar::new(),
            active_snapshot: AtomicBool::new(false),
            limits,
            pool: Arc::new(crate::api::graph_read::session::ReadPool::new(
                limits.threads_per_read,
            )),
        }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, ExecutionDispatchState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

mod schedule;
/// Noncloneable ownership of the dispatcher's real execution slot. It has no
/// caller deadline: only completion/drop of the actual maintenance work releases
/// admission, including when its initiating caller has gone away.
#[derive(Debug)]
pub(crate) struct MaintenanceExecutionPermit {
    dispatcher: Arc<ExecutionDispatcher>,
}

mod admission;
mod maintenance;
mod queue;
#[cfg(test)]
#[test]
fn stopped_dispatcher_refuses_reservations() {
    let dispatcher = ExecutionDispatcher::default();
    dispatcher.stop_admission();
    assert!(dispatcher.try_reserve().is_none());
    assert!(!dispatcher.active());
}

#[test]
fn parallel_access_fails_closed() {
    for id in ["health", "query", "search", "context"] {
        assert!(shared_read(id));
    }
    for id in ["build", "refresh", "maintenance", "other", "QUERY"] {
        assert!(!shared_read(id));
    }
}
pub(super) fn shared_read(id: &str) -> bool {
    matches!(id, "query" | "search" | "context" | "health")
}
