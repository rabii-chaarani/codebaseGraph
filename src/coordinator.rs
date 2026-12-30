mod client;
mod connections;
mod dispatch;
mod join;
mod owner;
mod server;
mod state;
mod transport;

pub(crate) use client::{CoordinatorApiConfig, CoordinatorClient};
pub(crate) use dispatch::ExecutionDispatcher;

use std::time::Duration;

const COORDINATOR_PROTOCOL_VERSION: u64 = 1;
// A legacy owner otherwise accepts syntax searches with semantic defaults.
fn protocol_version() -> u64 {
    if crate::api::syntax_v6() {
        2
    } else {
        COORDINATOR_PROTOCOL_VERSION
    }
}
const COORDINATOR_AUTHENTICATION_FAILED: &str = "coordinator_authentication_failed";
const COORDINATOR_REQUEST_RECEIVE_FAILED: &str = "coordinator_request_receive_failed";
const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
const ELECTION_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const STREAM_IO_TIMEOUT: Duration = Duration::from_secs(5);
const COMMAND_RETRY_TIMEOUT: Duration = Duration::from_secs(15);
const MONITOR_INTERVAL: Duration = Duration::from_secs(1);
const COORDINATOR_MAX_CONNECTIONS: usize = 32;
const COORDINATOR_POLL_INTERVAL: Duration = Duration::from_millis(10);
const COORDINATOR_FRAME_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_DEADLINE_MILLIS: u64 = 900;

#[cfg(test)]
mod tests;
