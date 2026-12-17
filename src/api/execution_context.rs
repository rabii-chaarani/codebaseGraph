//! Private API execution budget; never part of the public operation arguments.
use crate::api::ApiError;
use std::time::{Duration, Instant};

pub(crate) const MAX_CONNECTIONS: usize = 32;
pub(crate) const POLL_INTERVAL: Duration = Duration::from_millis(10);
pub(crate) const HOOK_TIMEOUT_HEADER: &str = "x-codebasegraph-timeout-ms";
pub(crate) const MAX_HOOK_TIMEOUT: Duration = Duration::from_millis(900);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ExecutionContext {
    pub(crate) deadline: Option<Instant>,
}

impl ExecutionContext {
    pub(crate) fn with_timeout(started: Instant, timeout: Duration) -> Self {
        Self {
            deadline: Some(started.checked_add(timeout).unwrap_or(started)),
        }
    }
}
mod deadline;
#[cfg(test)]
mod tests;
