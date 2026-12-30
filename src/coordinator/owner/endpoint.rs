use super::super::{
    protocol_version,
    state::{coordinator_token, restrict_state_permissions},
};
use super::*;
use crate::storage::atomic::write_json_atomically;
pub(super) fn bind() -> Result<(TcpListener, CoordinatorState), String> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("failed to bind repository coordinator: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure repository coordinator: {error}"))?;
    let endpoint = listener
        .local_addr()
        .map_err(|error| format!("failed to inspect repository coordinator address: {error}"))?;
    let state = CoordinatorState {
        version: protocol_version(),
        endpoint,
        token: coordinator_token(endpoint),
        pid: std::process::id(),
        supports_deadlines: true,
        supports_read_budget: true,
    };
    Ok((listener, state))
}
pub(super) fn publish(
    control: &CoordinatorControlPaths,
    state: &CoordinatorState,
) -> Result<(), String> {
    write_json_atomically(&control.state, state).map_err(|error| error.to_string())?;
    restrict_state_permissions(&control.state)
}
