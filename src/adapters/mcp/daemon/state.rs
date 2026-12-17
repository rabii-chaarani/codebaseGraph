use serde::{Deserialize, Serialize};

const DAEMON_FAILURE_SCHEMA_VERSION: u64 = 1;
pub(super) const MAX_FAILURE_MESSAGE_BYTES: usize = 4 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct McpDaemonState {
    pub(crate) pid: u32,
    pub(crate) version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) started_at_unix_ms: Option<u64>,
    pub(crate) endpoint: String,
    pub(crate) repository_fingerprint: String,
    pub(crate) service_id: String,
    pub(crate) control_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct McpDaemonFailure {
    schema_version: u64,
    pub(super) recorded_at_unix_ms: u64,
    pid: u32,
    version: String,
    repository_fingerprint: String,
    service_id: String,
    pub(super) phase: String,
    pub(super) message: String,
}

mod files;
pub(super) use files::*;
mod failures;
pub(super) use failures::*;
mod owner;
pub(super) use owner::*;
mod token;
pub(super) use token::*;
