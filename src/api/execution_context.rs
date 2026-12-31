//! Private API execution budget; never part of the public operation arguments.
use crate::api::ApiError;
use std::time::{Duration, Instant};

pub(crate) const MAX_HOOK_TIMEOUT: Duration = Duration::from_millis(900);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ExecutionContext {
    pub(crate) deadline: Option<Instant>,
    pub(crate) extended: bool,
}

impl ExecutionContext {
    pub(crate) fn with_timeout(started: Instant, timeout: Duration) -> Self {
        Self {
            deadline: Some(started.checked_add(timeout).unwrap_or(started)),
            extended: timeout > MAX_HOOK_TIMEOUT,
        }
    }
}
mod deadline;
#[cfg(test)]
mod tests;

pub(crate) fn peer_disconnected(peer: &std::net::TcpStream) -> bool {
    match peer.peek(&mut [0]) {
        Ok(n) => n == 0,
        Err(e) => !matches!(
            e.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
        ),
    }
}

pub(crate) fn shared_read(id: &str) -> bool {
    matches!(
        id,
        "calls"
            | "references"
            | "impact"
            | "resolve"
            | "query"
            | "search"
            | "context"
            | "change_impact"
            | "health"
    )
}
