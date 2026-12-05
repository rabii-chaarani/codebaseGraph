use super::state::{validate_state, CoordinatorState};
use super::{
    CONNECT_TIMEOUT, COORDINATOR_AUTHENTICATION_FAILED, COORDINATOR_FRAME_TIMEOUT,
    COORDINATOR_POLL_INTERVAL, COORDINATOR_PROTOCOL_VERSION, COORDINATOR_REQUEST_RECEIVE_FAILED,
    MAX_DEADLINE_MILLIS, MAX_FRAME_BYTES, STREAM_IO_TIMEOUT,
};
use crate::api::{ApiError, ExecutionContext, OperationInvocation, OperationResponse};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct CoordinatorRequest {
    pub(super) version: u64,
    pub(super) token: String,
    #[serde(default)]
    pub(super) timeout_ms: Option<u64>,
    pub(super) command: CoordinatorCommand,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub(super) enum CoordinatorCommand {
    Ping,
    Execute {
        operation_id: String,
        invocation: OperationInvocation,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", content = "value", rename_all = "snake_case")]
pub(super) enum CoordinatorReply {
    Pong,
    Success(OperationResponse),
    Failure(ApiError),
}

pub(super) fn send_to_state(
    state: &CoordinatorState,
    command: &CoordinatorCommand,
    context: ExecutionContext,
) -> Result<CoordinatorReply, ApiError> {
    send_to_state_with_context(state, command, context)
}

fn send_to_state_with_context(
    state: &CoordinatorState,
    command: &CoordinatorCommand,
    context: ExecutionContext,
) -> Result<CoordinatorReply, ApiError> {
    validate_state(state).map_err(|error| ApiError::new("coordinator_protocol_error", error))?;
    context.remaining()?;
    let ping = matches!(command, CoordinatorCommand::Ping);
    let connect_deadline = context.deadline.unwrap_or_else(|| {
        Instant::now()
            + if ping {
                STREAM_IO_TIMEOUT
            } else {
                CONNECT_TIMEOUT
            }
    });
    let connect_budget =
        CONNECT_TIMEOUT.min(connect_deadline.saturating_duration_since(Instant::now()));
    if connect_budget.is_zero() {
        return Err(ExecutionContext::expired_error());
    }
    let mut stream =
        TcpStream::connect_timeout(&state.endpoint, connect_budget).map_err(|error| {
            if context
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
            {
                ExecutionContext::expired_error()
            } else {
                ApiError::new(
                    "coordinator_unavailable",
                    format!("failed to connect to repository coordinator: {error}"),
                )
                .retryable(true)
            }
        })?;
    stream.set_nonblocking(true).map_err(|error| {
        ApiError::new(
            "coordinator_unavailable",
            format!("failed to configure coordinator stream: {error}"),
        )
        .retryable(true)
    })?;
    let timeout_ms = context
        .remaining()?
        .map(|remaining| remaining.as_nanos().saturating_add(999_999) / 1_000_000)
        .map(|millis| millis.clamp(1, u128::from(MAX_DEADLINE_MILLIS)) as u64);
    let coordinator_deadline =
        timeout_ms.map(|timeout| Instant::now() + Duration::from_millis(timeout));
    let execution_deadline = context
        .deadline
        .into_iter()
        .chain(coordinator_deadline)
        .min();
    let write_deadline = execution_deadline
        .unwrap_or_else(|| Instant::now() + COORDINATOR_FRAME_TIMEOUT)
        .min(Instant::now() + COORDINATOR_FRAME_TIMEOUT);
    write_frame_until(
        &mut stream,
        &CoordinatorRequest {
            version: COORDINATOR_PROTOCOL_VERSION,
            token: state.token.clone(),
            timeout_ms,
            command: clone_command(command),
        },
        write_deadline,
    )
    .map_err(|error| {
        if execution_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            ExecutionContext::expired_error()
        } else {
            ApiError::new("coordinator_transport_error", error).retryable(ping)
        }
    })?;
    let read_deadline =
        execution_deadline.or_else(|| ping.then_some(Instant::now() + STREAM_IO_TIMEOUT));
    read_frame_with_policy(&mut stream, read_deadline, read_deadline.is_none()).map_err(|error| {
        if execution_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            ExecutionContext::expired_error()
        } else {
            ApiError::new("coordinator_transport_error", error).retryable(ping)
        }
    })
}

pub(super) fn ping_state(state: &CoordinatorState) -> Result<(), String> {
    ping_state_with_context(state, ExecutionContext::default())
}

pub(super) fn ping_state_with_context(
    state: &CoordinatorState,
    context: ExecutionContext,
) -> Result<(), String> {
    match send_to_state_with_context(state, &CoordinatorCommand::Ping, context)
        .map_err(|error| error.message)?
    {
        CoordinatorReply::Pong => Ok(()),
        _ => Err("repository coordinator did not answer ping".to_string()),
    }
}

pub(super) fn reply_requires_route_refresh(reply: &CoordinatorReply) -> bool {
    matches!(
        reply,
        CoordinatorReply::Failure(error) if error.code == COORDINATOR_AUTHENTICATION_FAILED
    )
}

pub(super) fn reply_is_safe_to_retry(reply: &CoordinatorReply) -> bool {
    matches!(
        reply,
        CoordinatorReply::Failure(error)
            if error.code == COORDINATOR_REQUEST_RECEIVE_FAILED && error.retryable
    )
}

fn clone_command(command: &CoordinatorCommand) -> CoordinatorCommand {
    match command {
        CoordinatorCommand::Ping => CoordinatorCommand::Ping,
        CoordinatorCommand::Execute {
            operation_id,
            invocation,
        } => CoordinatorCommand::Execute {
            operation_id: operation_id.clone(),
            invocation: invocation.clone(),
        },
    }
}

#[cfg(test)]
pub(super) fn receive_request(
    stream: &mut TcpStream,
) -> Result<CoordinatorRequest, CoordinatorReply> {
    read_frame_until(stream, Instant::now() + COORDINATOR_FRAME_TIMEOUT)
        .map_err(coordinator_request_receive_failure)
}

pub(super) fn coordinator_request_receive_failure(error: String) -> CoordinatorReply {
    CoordinatorReply::Failure(
        ApiError::new(COORDINATOR_REQUEST_RECEIVE_FAILED, error).retryable(true),
    )
}

#[cfg(test)]
pub(super) fn write_frame<T: Serialize>(stream: &mut TcpStream, value: &T) -> Result<(), String> {
    write_frame_until(stream, value, Instant::now() + COORDINATOR_FRAME_TIMEOUT)
}

pub(super) fn write_frame_until<T: Serialize>(
    stream: &mut TcpStream,
    value: &T,
    deadline: Instant,
) -> Result<(), String> {
    let mut payload = Vec::new();
    payload
        .try_reserve(4096)
        .map_err(|_| "repository coordinator frame allocation failed".to_string())?;
    serde_json::to_writer(&mut payload, value)
        .map_err(|error| format!("failed to encode repository coordinator frame: {error}"))?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(format!(
            "repository coordinator frame exceeds {MAX_FRAME_BYTES} bytes"
        ));
    }
    payload.push(b'\n');
    stream
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure coordinator stream: {error}"))?;
    let mut offset = 0;
    while offset < payload.len() {
        if Instant::now() >= deadline {
            return Err("timed out writing repository coordinator frame".to_string());
        }
        match stream.write(&payload[offset..]) {
            Ok(0) => return Err("repository coordinator stream closed while writing".to_string()),
            Ok(written) => offset += written,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(
                    COORDINATOR_POLL_INTERVAL
                        .min(deadline.saturating_duration_since(Instant::now())),
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                return Err(format!(
                    "failed to write repository coordinator frame: {error}"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn read_frame<T: DeserializeOwned>(stream: &mut TcpStream) -> Result<T, String> {
    read_frame_until(stream, Instant::now() + COORDINATOR_FRAME_TIMEOUT)
}

pub(super) fn read_frame_until<T: DeserializeOwned>(
    stream: &mut TcpStream,
    deadline: Instant,
) -> Result<T, String> {
    read_frame_with_policy(stream, Some(deadline), false)
}

fn read_frame_with_policy<T: DeserializeOwned>(
    stream: &mut TcpStream,
    deadline: Option<Instant>,
    start_timeout_after_first_byte: bool,
) -> Result<T, String> {
    stream
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure coordinator stream: {error}"))?;
    let mut payload = Vec::new();
    payload
        .try_reserve(4096)
        .map_err(|_| "repository coordinator frame allocation failed".to_string())?;
    let mut buffer = [0_u8; 8192];
    let mut deadline = deadline;
    loop {
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return Err("timed out reading repository coordinator frame".to_string());
        }
        match stream.read(&mut buffer) {
            Ok(0) if payload.is_empty() => {
                return Err("repository coordinator frame is missing".to_string());
            }
            Ok(0) => return Err("repository coordinator frame ended before newline".to_string()),
            Ok(read) => {
                if start_timeout_after_first_byte && deadline.is_none() {
                    deadline = Some(Instant::now() + COORDINATOR_FRAME_TIMEOUT);
                }
                let frame_end = buffer[..read].iter().position(|byte| *byte == b'\n');
                let bytes_to_append = frame_end.unwrap_or(read);
                if payload.len().saturating_add(bytes_to_append) > MAX_FRAME_BYTES {
                    return Err(format!(
                        "repository coordinator frame exceeds {MAX_FRAME_BYTES} bytes"
                    ));
                }
                payload.extend_from_slice(&buffer[..bytes_to_append]);
                if frame_end.is_some() {
                    return serde_json::from_slice(&payload).map_err(|error| {
                        format!("failed to decode repository coordinator frame: {error}")
                    });
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let pause = deadline
                    .map(|deadline| {
                        COORDINATOR_POLL_INTERVAL
                            .min(deadline.saturating_duration_since(Instant::now()))
                    })
                    .unwrap_or(COORDINATOR_POLL_INTERVAL);
                if !pause.is_zero() {
                    thread::sleep(pause);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                return Err(format!(
                    "failed to read repository coordinator frame: {error}"
                ))
            }
        }
    }
}

pub(super) fn coordinator_protocol_error(message: impl Into<String>) -> ApiError {
    ApiError::new("coordinator_protocol_error", message.into())
}
