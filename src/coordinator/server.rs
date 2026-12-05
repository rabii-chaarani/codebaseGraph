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
        move |operation_id, mut invocation| {
            identity
                .validate()
                .map_err(|error| ApiError::new("repository_identity_changed", error))?;
            invocation.repo = selector.clone();
            let confirmation =
                api.prepare_legacy_confirmation_request(operation_id, &invocation)?;
            Ok((invocation, confirmation))
        },
        move |operation_id, invocation, context, confirmation| {
            context.remaining()?;
            owner_api.execute_invocation_with_legacy_confirmation(
                operation_id,
                invocation,
                confirmation,
            )
        },
    );
}

pub(super) fn serve_owner_with_executor<P, E>(
    listener: TcpListener,
    state: &CoordinatorState,
    stop: &AtomicBool,
    dispatcher: &Arc<ExecutionDispatcher>,
    prepare: P,
    execute: E,
) where
    P: Fn(&str, OperationInvocation) -> Result<(OperationInvocation, Option<bool>), ApiError>
        + Send
        + Sync
        + 'static,
    E: Fn(
            &str,
            &OperationInvocation,
            ExecutionContext,
            Option<bool>,
        ) -> Result<OperationResponse, ApiError>
        + Send
        + Sync
        + 'static,
{
    let dispatcher = Arc::clone(dispatcher);
    let worker_dispatcher = Arc::clone(&dispatcher);
    let worker_state = state.clone();
    let prepare = Arc::new(prepare);
    let execute = Arc::new(execute);
    let worker_execute = Arc::clone(&execute);
    let worker = spawn_execution_worker(move || {
        while let Some(job) = worker_dispatcher.take() {
            let reply = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if job.context.remaining().is_err() {
                    None
                } else {
                    match worker_execute(
                        &job.operation_id,
                        &job.invocation,
                        job.context,
                        job.legacy_confirmation,
                    ) {
                        Ok(mut response) if job.context.remaining().is_ok() => {
                            attach_coordinator_status(&mut response, &worker_state);
                            Some(CoordinatorReply::Success(response))
                        }
                        Ok(_) if job.context.remaining().is_err() => None,
                        Ok(_) => None,
                        Err(_) if job.context.remaining().is_err() => None,
                        Err(error) => Some(CoordinatorReply::Failure(error)),
                    }
                }
            }))
            .unwrap_or(None);
            worker_dispatcher.finish_one();
            if let Some(reply) = reply {
                let registry = Arc::clone(&job._connection.registry);
                registry.send_response(job.stream, reply, job._connection);
            } else {
                let _ = job.stream.shutdown(std::net::Shutdown::Both);
                drop(job._connection);
            }
        }
    });

    let Ok(worker) = worker else {
        dispatcher.stop_admission();
        return;
    };
    let registry = Arc::new(ConnectionRegistry::default());
    let mut handlers = Vec::new();
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let accepted_at = Instant::now();
                if stream.set_nonblocking(true).is_err() {
                    continue;
                }
                let Ok(connection) = registry.register(&stream) else {
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                    continue;
                };
                let server_state = state.clone();
                let server_dispatcher = Arc::clone(&dispatcher);
                let server_prepare = Arc::clone(&prepare);
                if let Ok(handler) = thread::Builder::new()
                    .name("codebase-graph-coordinator-client".to_string())
                    .spawn(move || {
                        handle_connection_dispatch(
                            &mut stream,
                            accepted_at,
                            &server_state,
                            &server_dispatcher,
                            connection,
                            server_prepare,
                        );
                    })
                {
                    handlers.push(handler);
                }
                let mut index = 0;
                while index < handlers.len() {
                    if handlers[index].is_finished() {
                        let handler = handlers.swap_remove(index);
                        let _ = handler.join();
                    } else {
                        index += 1;
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(COORDINATOR_POLL_INTERVAL);
            }
            Err(_) => thread::sleep(COORDINATOR_POLL_INTERVAL),
        }
    }
    dispatcher.stop_admission();
    registry.close_all();
    for handler in handlers {
        let _ = handler.join();
    }
    let _ = worker.join();
    registry.close_all();
    registry.join_writers();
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

pub(super) fn handle_connection_dispatch<P>(
    stream: &mut TcpStream,
    accepted_at: Instant,
    state: &CoordinatorState,
    dispatcher: &ExecutionDispatcher,
    connection: ConnectionPermit,
    prepare: Arc<P>,
) where
    P: Fn(&str, OperationInvocation) -> Result<(OperationInvocation, Option<bool>), ApiError>
        + Send
        + Sync
        + 'static,
{
    let request_deadline = accepted_at + COORDINATOR_FRAME_TIMEOUT;
    let request: CoordinatorRequest = match read_frame_until(stream, request_deadline) {
        Ok(request) => request,
        Err(error) => {
            let reply = coordinator_request_receive_failure(error);
            let _ = write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
            return;
        }
    };
    if request.version != COORDINATOR_PROTOCOL_VERSION || request.token != state.token {
        let reply = CoordinatorReply::Failure(ApiError::new(
            COORDINATOR_AUTHENTICATION_FAILED,
            "repository coordinator protocol or token is invalid",
        ));
        let _ = write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
        return;
    }
    match request.command {
        CoordinatorCommand::Ping => {
            let _ = write_frame_until(
                stream,
                &CoordinatorReply::Pong,
                Instant::now() + COORDINATOR_FRAME_TIMEOUT,
            );
        }
        CoordinatorCommand::Execute {
            operation_id,
            invocation,
        } => {
            if request.timeout_ms.is_some() && !matches!(operation_id.as_str(), "health" | "search")
            {
                let reply = CoordinatorReply::Failure(ApiError::new(
                    "invalid_coordinator_deadline",
                    "bounded coordinator execution is only supported for health and search",
                ));
                let _ =
                    write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
                return;
            }
            let context = match coordinator_execution_context(request.timeout_ms, accepted_at) {
                Ok(context) => context,
                Err(error) => {
                    let reply = CoordinatorReply::Failure(error);
                    let _ = write_frame_until(
                        stream,
                        &reply,
                        Instant::now() + COORDINATOR_FRAME_TIMEOUT,
                    );
                    return;
                }
            };
            let (invocation, legacy_confirmation) = match prepare(&operation_id, invocation) {
                Ok(prepared) => prepared,
                Err(error) => {
                    let reply = CoordinatorReply::Failure(error);
                    let _ = write_frame_until(
                        stream,
                        &reply,
                        Instant::now() + COORDINATOR_FRAME_TIMEOUT,
                    );
                    return;
                }
            };
            if context.remaining().is_err() {
                let reply = CoordinatorReply::Failure(ExecutionContext::expired_error());
                let _ =
                    write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
                return;
            }
            let Ok(job_stream) = stream.try_clone() else {
                return;
            };
            let job = ExecutionJob {
                operation_id,
                invocation,
                context,
                legacy_confirmation,
                stream: job_stream,
                _connection: connection,
            };
            if let Err(job) = dispatcher.try_submit(job) {
                let reply = CoordinatorReply::Failure(
                    ApiError::new(
                        "graph_busy",
                        "repository graph executor is already handling another operation",
                    )
                    .retryable(true),
                );
                let _ =
                    write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
                drop(job);
            }
        }
    }
}

fn coordinator_execution_context(
    timeout_ms: Option<u64>,
    accepted_at: Instant,
) -> Result<ExecutionContext, ApiError> {
    let Some(timeout_ms) = timeout_ms else {
        return Ok(ExecutionContext::default());
    };
    if timeout_ms == 0 {
        return Err(ApiError::new(
            "invalid_coordinator_deadline",
            "coordinator timeout_ms must be greater than zero",
        ));
    }
    let timeout = Duration::from_millis(timeout_ms.min(MAX_DEADLINE_MILLIS));
    Ok(ExecutionContext::with_timeout(accepted_at, timeout))
}

fn attach_coordinator_status(response: &mut OperationResponse, state: &CoordinatorState) {
    if response.operation != "health" {
        return;
    }
    let status = serde_json::json!({
        "role": "owner",
        "pid": state.pid,
        "endpoint": state.endpoint.to_string(),
    });
    if let Some(structured) = response.payload.get_mut("structured") {
        if let Some(object) = structured.as_object_mut() {
            object.insert("coordinator".to_string(), status);
        }
    } else if let Some(object) = response.payload.as_object_mut() {
        object.insert("coordinator".to_string(), status);
    }
}
