use super::{
    options::McpHttpOptions,
    protocol::{
        handle_mcp_message_with_context, is_supported_protocol_version, parse_mcp_payload,
        rpc_error,
    },
    refresh::start_configured_api,
    state::{McpHttpState, SessionIdGenerationError},
};
use crate::api::{ApiError, ExecutionContext, HOOK_TIMEOUT_HEADER, MAX_HOOK_TIMEOUT};
use serde_json::json;
use std::{
    collections::BTreeMap,
    net::TcpListener,
    time::{Duration, Instant},
};

pub(crate) const MAX_HTTP_HEADER_BYTES: usize = 32 * 1024;
pub(crate) const MAX_HTTP_BODY_BYTES: usize = 1_000_000;

pub(crate) fn serve_mcp_http(options: &McpHttpOptions) -> Result<(), String> {
    let listener = options.bind_listener()?;
    let mut options = options.clone();
    options.serve.api = Some(start_configured_api(&options.serve)?);
    serve_mcp_http_listener(&options, listener, None)
}

pub(in crate::adapters) fn serve_mcp_http_listener(
    options: &McpHttpOptions,
    listener: TcpListener,
    max_requests: Option<usize>,
) -> Result<(), String> {
    super::dispatcher::serve_http_dispatcher(listener, options, max_requests, |_, _| None)
}

mod handler;
pub(in crate::adapters) use handler::handle_mcp_http_request;
pub(crate) use handler::handle_mcp_http_request_with_context;
mod deferred;
mod response;
mod session;
pub(crate) use deferred::prepare_deferred_tool_call;
mod access;
mod errors;
mod origin;
mod reason;
mod timeout;
mod validation;
pub(crate) use errors::{deadline_tool_response, graph_busy_response};
pub(in crate::adapters) use reason::http_reason;
use timeout::request_execution_context;
use validation::validate_mcp_http_request;
#[derive(Debug, Clone)]
pub(in crate::adapters) struct HttpRequest {
    pub(in crate::adapters) method: String,
    pub(in crate::adapters) path: String,
    pub(in crate::adapters) headers: BTreeMap<String, String>,
    pub(in crate::adapters) body: Vec<u8>,
    pub(in crate::adapters) body_too_large: bool,
}

impl HttpRequest {
    pub(in crate::adapters) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

#[derive(Debug)]
pub(in crate::adapters) struct HttpResponse {
    pub(in crate::adapters) status: u16,
    pub(in crate::adapters) payload: serde_json::Value,
    pub(in crate::adapters) headers: Vec<(String, String)>,
}

impl HttpResponse {
    pub(in crate::adapters) fn json(status: u16, payload: serde_json::Value) -> Self {
        Self {
            status,
            payload,
            headers: Vec::new(),
        }
    }
}

pub(in crate::adapters) fn is_local_host(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

mod lookup;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn hook_budget_clamps_large_values() {
    assert_eq!(timeout::parse("9999999").unwrap(), MAX_HOOK_TIMEOUT);
    assert!(timeout::parse("0").is_none());
}
