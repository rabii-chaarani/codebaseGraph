use super::connections::ConnectionPermit;
use crate::api::{ExecutionContext, OperationInvocation};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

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
    pub(super) job: Option<ExecutionJob>,
    pub(super) active: bool,
    stopping: bool,
}

#[derive(Debug, Default)]
pub(crate) struct ExecutionDispatcher {
    pub(super) state: Mutex<ExecutionDispatchState>,
    ready: Condvar,
    active_snapshot: AtomicBool,
}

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
