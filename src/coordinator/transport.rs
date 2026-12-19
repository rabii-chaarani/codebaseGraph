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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) read_budget_ms: Option<u64>,
    pub(super) command: CoordinatorCommand,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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

mod chunk;
mod connect;
mod frame;
mod read;
mod request;
mod write;
pub(super) use read::read_frame_until;
pub(super) use request::send_to_state;
pub(super) use stream::write_frame_until;
mod stream;
use stream::{configure, pause};
mod reply;
pub(super) use reply::{
    ping_state, ping_state_with_context, reply_is_safe_to_retry, reply_requires_route_refresh,
};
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

#[cfg(test)]
pub(super) fn read_frame<T: DeserializeOwned>(stream: &mut TcpStream) -> Result<T, String> {
    read_frame_until(stream, Instant::now() + COORDINATOR_FRAME_TIMEOUT)
}

pub(super) fn coordinator_protocol_error(message: impl Into<String>) -> ApiError {
    ApiError::new("coordinator_protocol_error", message.into())
}
#[cfg(test)]
#[test]
fn newline_terminates_the_first_frame() {
    let mut payload = b"ab".to_vec();
    assert!(frame::append(&mut payload, b"c\nextra").unwrap());
    assert_eq!(payload, b"abc");
}
