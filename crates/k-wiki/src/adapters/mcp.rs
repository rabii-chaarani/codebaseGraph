use super::{TransportError, TransportPayload};
use crate::api;
use serde_json::{json, Value};

const SERVER_NAME: &str = "Knowledge Wiki";
const PROTOCOL_VERSION: &str = "2025-11-25";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolAccess {
    Read,
    Write,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolDefinition {
    pub identifier: &'static str,
    pub display_name: &'static str,
    pub access: ToolAccess,
    pub description: &'static str,
}

#[derive(Debug, Default)]
pub struct McpSession {
    pub protocol_version: Option<String>,
    pub initialized: bool,
}

pub fn server_name() -> &'static str {
    SERVER_NAME
}

pub fn protocol_version() -> &'static str {
    PROTOCOL_VERSION
}

mod call;
mod messages;
mod protocol;
mod request;
mod response;
mod tools;
pub use messages::handle_message;
pub use protocol::negotiate_protocol_version;
pub use request::dispatch_api;
pub use response::rpc_error;
pub use tools::{generate_tool_specs, tools};

#[cfg(test)]
mod tests;
