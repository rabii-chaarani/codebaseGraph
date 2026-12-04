mod attempts;
mod backoff;
mod observation;

use attempts::retry_refresh;
use observation::report_attempt;

use crate::protocol::NativeSyntaxMaterializationResponse;
use std::collections::BTreeSet;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RefreshRetryPolicy {
    pub(crate) initial_delay: Duration,
    pub(crate) max_delay: Duration,
}

pub(crate) trait RefreshObserver {
    fn before_attempt(&mut self, _event_count: usize, _changed_paths: usize) -> Result<(), String> {
        Ok(())
    }

    fn on_success(
        &mut self,
        response: &NativeSyntaxMaterializationResponse,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String>;

    fn on_error(
        &mut self,
        error: &str,
        retrying: bool,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String>;
}

pub(crate) fn execute_refresh_with_policy(
    observer: &mut impl RefreshObserver,
    event_count: usize,
    paths: &BTreeSet<String>,
    full_rescan: bool,
    policy: RefreshRetryPolicy,
    refresh: impl FnMut(Vec<String>) -> Result<NativeSyntaxMaterializationResponse, String>,
) -> Result<bool, String> {
    execute_refresh_with_policy_limit(
        observer,
        event_count,
        paths,
        full_rescan,
        policy,
        None,
        refresh,
    )
}

pub(super) fn execute_refresh_with_policy_limit(
    observer: &mut impl RefreshObserver,
    event_count: usize,
    paths: &BTreeSet<String>,
    full_rescan: bool,
    policy: RefreshRetryPolicy,
    max_attempts: Option<usize>,
    mut refresh: impl FnMut(Vec<String>) -> Result<NativeSyntaxMaterializationResponse, String>,
) -> Result<bool, String> {
    let changed_paths = paths.len();
    if changed_paths == 0 && !full_rescan {
        return Ok(true);
    }
    let candidates = if full_rescan {
        Vec::new()
    } else {
        paths.iter().cloned().collect()
    };
    retry_refresh(policy, max_attempts, || {
        observer.before_attempt(event_count, changed_paths)?;
        let outcome = refresh(candidates.clone());
        report_attempt(observer, outcome, event_count, changed_paths)
    })
}

enum RefreshAttempt {
    Complete(bool),
    Retry,
}
