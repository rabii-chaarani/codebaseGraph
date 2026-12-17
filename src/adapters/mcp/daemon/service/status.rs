use super::*;
use commands::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub(in crate::adapters::mcp::daemon) struct PlatformServiceStatus {
    manager: &'static str,
    pub(in crate::adapters::mcp::daemon) manifest_present: bool,
    pub(in crate::adapters::mcp::daemon) manifest_current: bool,
    pub(in crate::adapters::mcp::daemon) loaded: Option<bool>,
    pub(in crate::adapters::mcp::daemon) state: String,
    pub(in crate::adapters::mcp::daemon) manager_state: Option<String>,
    pub(in crate::adapters::mcp::daemon) pid: Option<u32>,
    pub(in crate::adapters::mcp::daemon) last_exit_code: Option<i32>,
    pub(in crate::adapters::mcp::daemon) result: Option<String>,
    pub(in crate::adapters::mcp::daemon) query_error: Option<String>,
}

mod initial;
mod launchd;
mod scheduler;
mod systemd;
pub(in crate::adapters::mcp::daemon) use launchd::*;
pub(in crate::adapters::mcp::daemon) use scheduler::*;
pub(in crate::adapters::mcp::daemon) use systemd::*;
