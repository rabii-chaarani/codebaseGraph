mod attempt;
mod outcome;
mod repository;

use super::config::RefreshServiceConfig;
use super::retry::RefreshRetryPolicy;
use super::state::RefreshState;
use crate::api::context::RepositoryIdentity;
use crate::api::contracts::RepoSelector;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::time::Instant;

const REFRESH_ELECTION_INTERVAL: Duration = Duration::from_secs(1);

pub(super) enum RefreshServiceExit {
    StoppedAfterDrain,
    LegacyDisabled(String),
}

pub(super) fn run_refresh_service(
    selector: RepoSelector,
    config: RefreshServiceConfig,
    state: &Arc<RefreshState>,
) -> Result<RefreshServiceExit, String> {
    let mut supervisor = RefreshSupervisor::new(state);
    while !state.is_stopping() {
        match supervisor.attempt(&selector, config) {
            Ok(Some(exit)) => return Ok(exit),
            Ok(None) => {}
            Err((backend, error)) => supervisor.wait_blocked(backend, error),
        }
    }
    Ok(RefreshServiceExit::StoppedAfterDrain)
}

struct RefreshSupervisor<'a> {
    state: &'a Arc<RefreshState>,
    identity: Option<RepositoryIdentity>,
    retry_delay: Duration,
    blocked_delay: Duration,
}

fn supervisor_wait(state: &Arc<RefreshState>, delay: Duration) {
    let started = Instant::now();
    while started.elapsed() < delay && !state.is_stopping() {
        thread::sleep(Duration::from_millis(50).min(delay.saturating_sub(started.elapsed())));
    }
}

fn refresh_election_delay() -> Duration {
    REFRESH_ELECTION_INTERVAL
        .saturating_add(Duration::from_millis(u64::from(std::process::id() % 251)))
}

#[cfg(test)]
#[path = "tests/supervisor.rs"]
mod tests;

impl<'a> RefreshSupervisor<'a> {
    const RETRY: RefreshRetryPolicy = RefreshRetryPolicy {
        initial_delay: Duration::from_millis(250),
        max_delay: Duration::from_secs(5),
    };

    const BLOCKED: RefreshRetryPolicy = RefreshRetryPolicy {
        initial_delay: Duration::from_secs(5),
        max_delay: Duration::from_secs(60),
    };
}
