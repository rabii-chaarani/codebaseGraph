use super::{RefreshServiceConfig, RefreshState, RefreshSupervisor};
use std::{sync::Arc, time::Duration};

#[test]
fn retry_backoff_caps_and_resets() {
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let mut supervisor = RefreshSupervisor::new(&state);
    for millis in [250, 500, 1_000, 2_000, 4_000, 5_000, 5_000] {
        let delay = RefreshSupervisor::RETRY.take_delay(&mut supervisor.retry_delay);
        assert_eq!(delay, Duration::from_millis(millis));
    }
    supervisor.finish_leader(Ok(()));
    assert_eq!(supervisor.retry_delay, Duration::from_millis(250));
}

#[test]
fn blocked_backoff_caps_and_resets() {
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let mut supervisor = RefreshSupervisor::new(&state);
    for seconds in [5, 10, 20, 40, 60, 60] {
        let delay = RefreshSupervisor::BLOCKED.take_delay(&mut supervisor.blocked_delay);
        assert_eq!(delay, Duration::from_secs(seconds));
    }
    supervisor.finish_leader(Ok(()));
    assert_eq!(supervisor.blocked_delay, Duration::from_secs(5));
}
