mod ownership;
mod paths;
mod read;
mod token;
use super::COORDINATOR_PROTOCOL_VERSION;
pub(super) use ownership::{remove_owned_state, restrict_state_permissions};
pub(super) use paths::{coordinator_control_paths, CoordinatorControlPaths};
pub(super) use read::read_coordinator_state;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::SocketAddr;
use std::path::Path;
pub(super) use token::coordinator_token;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CoordinatorState {
    pub(super) version: u64,
    pub(super) endpoint: SocketAddr,
    pub(super) token: String,
    pub(super) pid: u32,
    #[serde(default)]
    pub(super) supports_deadlines: bool,
    #[serde(default)]
    pub(super) supports_read_budget: bool,
}

pub(super) fn validate_state(state: &CoordinatorState) -> Result<(), String> {
    if state.version != COORDINATOR_PROTOCOL_VERSION {
        return Err(format!(
            "unsupported repository coordinator protocol version {}",
            state.version
        ));
    }
    if !state.endpoint.ip().is_loopback() || state.token.len() != 64 {
        return Err("repository coordinator state is invalid".to_string());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn oversized_state_is_rejected_before_parsing() {
    let bytes = vec![0; super::MAX_FRAME_BYTES + 1];
    assert_eq!(
        read::decode(&bytes).unwrap_err(),
        "repository coordinator state is too large"
    );
}
