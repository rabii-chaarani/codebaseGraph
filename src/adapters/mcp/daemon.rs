mod config;
mod identity;
mod lifecycle;
mod probe;
mod process;
mod serve;
mod service;
mod state;

pub(crate) use config::{McpDaemonOptions, McpDaemonSpec};
pub(crate) use identity::{repository_fingerprint, service_id, stable_daemon_port};
pub(crate) use lifecycle::{start_mcp_daemon, status_mcp_daemon, stop_mcp_daemon};
pub(crate) use probe::verify_daemon_endpoint;
pub(crate) use serve::serve_mcp_daemon;

use std::time::Duration;

pub(crate) const DAEMON_TRANSPORT_VERSION: &str = "streamable-http-v1";
const DAEMON_HEALTH_PATH: &str = "/_codebasegraph/health";
const DAEMON_SHUTDOWN_PATH: &str = "/_codebasegraph/shutdown";
const CONTROL_HEADER: &str = "x-codebasegraph-control-token";
const START_TIMEOUT: Duration = Duration::from_secs(20);
const STOP_TIMEOUT: Duration = Duration::from_secs(5);

#[cfg(test)]
mod tests;
