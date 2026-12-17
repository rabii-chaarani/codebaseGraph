use super::{state::*, *};
use fs2::FileExt;
use std::net::TcpListener;
mod api;
mod control;
mod environment;
mod listener;
mod publish;
pub(crate) fn serve_mcp_daemon(options: &McpDaemonOptions) -> Result<(), String> {
    let spec = McpDaemonSpec::from_options(options)?;
    let lock = environment::acquire(&spec)?;
    let listener = listener::bind_daemon_listener(&spec).map_err(|error| {
        record_daemon_failure_message(
            &spec,
            "listener_bind",
            format!("failed to bind or activate managed MCP daemon: {error}"),
        )
    })?;

    let http = api::initialize(&spec)?;
    let state = publish::publish(&spec)?;
    let result = control::daemon_accept_loop(&http, listener, &state);
    remove_state_if_owned(&spec.state_path(), state.pid);
    let _ = FileExt::unlock(&lock);
    result.map_err(|error| record_daemon_failure_message(&spec, "accept_loop", error))
}

pub(super) fn authorized(method: &str, provided: Option<&str>, expected: &str) -> bool {
    method == "POST" && provided == Some(expected)
}
