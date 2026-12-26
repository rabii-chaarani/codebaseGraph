use super::connections::{ConnectionPermit, ConnectionRegistry};
use super::dispatch::{ExecutionDispatcher, ExecutionJob};
use super::state::CoordinatorState;
use super::transport::{
    coordinator_request_receive_failure, read_frame_until, write_frame_until, CoordinatorCommand,
    CoordinatorReply, CoordinatorRequest,
};
use super::{
    COORDINATOR_AUTHENTICATION_FAILED, COORDINATOR_FRAME_TIMEOUT, COORDINATOR_POLL_INTERVAL,
    COORDINATOR_PROTOCOL_VERSION, MAX_DEADLINE_MILLIS,
};
use crate::api::context::RepositoryIdentity;
use crate::api::{
    ApiError, CodebaseGraphApi, ExecutionContext, OperationInvocation, OperationResponse,
    RepoSelector,
};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

mod admission;
mod handler;
mod listener;
mod request;
mod runtime;
mod status;
mod worker;
pub(super) use handler::{busy, handle_connection_dispatch};
pub(super) use runtime::serve_owner_with_executor;
type Prepare = dyn Fn(&str, OperationInvocation) -> Result<(OperationInvocation, Option<bool>), ApiError>
    + Send
    + Sync;
type Execute = dyn Fn(
        &str,
        &OperationInvocation,
        ExecutionContext,
        Option<bool>,
    ) -> Result<OperationResponse, ApiError>
    + Send
    + Sync;
pub(super) fn serve_owner(
    listener: TcpListener,
    api: &CodebaseGraphApi,
    selector: &RepoSelector,
    identity: &RepositoryIdentity,
    state: &CoordinatorState,
    stop: &AtomicBool,
    dispatcher: &Arc<ExecutionDispatcher>,
) {
    let api = api.clone();
    let selector = selector.clone();
    let identity = identity.clone();
    let owner_api = api.clone();
    serve_owner_with_executor(
        listener,
        state,
        stop,
        dispatcher,
        move |operation_id, invocation| {
            prepare_request(&identity, &selector, &api, operation_id, invocation)
        },
        move |id, invocation, context, confirmation| {
            context.remaining()?;
            owner_api.execute_invocation_with_legacy_confirmation(id, invocation, confirmation)
        },
    );
}
fn prepare_request(
    identity: &RepositoryIdentity,
    selector: &RepoSelector,
    api: &CodebaseGraphApi,
    operation_id: &str,
    mut invocation: OperationInvocation,
) -> Result<(OperationInvocation, Option<bool>), ApiError> {
    identity
        .validate()
        .map_err(|error| ApiError::new("repository_identity_changed", error))?;
    invocation.repo = selector.clone();
    let confirmation = api.prepare_legacy_confirmation_request(operation_id, &invocation)?;
    Ok((invocation, confirmation))
}
#[cfg(test)]
thread_local! {
    pub(super) static INJECT_EXECUTOR_SPAWN_FAILURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn spawn_execution_worker<F: FnOnce() + Send + 'static>(
    body: F,
) -> std::io::Result<JoinHandle<()>> {
    #[cfg(test)]
    if INJECT_EXECUTOR_SPAWN_FAILURE.with(|flag| flag.replace(false)) {
        drop(body);
        return Err(std::io::Error::other("fixture executor spawn failure"));
    }
    thread::Builder::new()
        .name("codebase-graph-coordinator-executor".into())
        .spawn(body)
}

#[cfg(test)]
#[test]
fn bounded_mutations_are_rejected_before_execution() {
    let error = admission::context("refresh", Some(10), Instant::now()).unwrap_err();
    assert_eq!(error.code, "invalid_coordinator_deadline");
}
