use super::{WatchChangeBatch, WatchLoopHooks, WatchSchedule};
use crate::api::refresh::batch::window::{open_window, remaining_wait};
use std::time::{Duration, Instant};

fn change(path: &str) -> WatchChangeBatch {
    let mut batch = WatchChangeBatch::default();
    batch.event_count = 1;
    batch.extend_paths([path.to_string()]);
    batch
}

#[test]
fn sustained_changes_do_not_extend_batch_max_wait() {
    let start = Instant::now();
    let mut window = open_window(start, Duration::from_millis(5), Duration::from_millis(8));
    let at = |millis| start + Duration::from_millis(millis);
    assert_eq!(
        remaining_wait(&window, at(4)),
        Some(Duration::from_millis(1))
    );
    window.record_activity(at(4));
    assert_eq!(
        remaining_wait(&window, at(4)),
        Some(Duration::from_millis(4))
    );
    window.record_activity(at(7));
    assert_eq!(
        remaining_wait(&window, at(7)),
        Some(Duration::from_millis(1))
    );
    assert_eq!(remaining_wait(&window, at(8)), None);
}

#[test]
fn retry_keeps_new_changes_until_its_deadline() {
    let interval = Duration::from_secs(3600);
    let mut schedule = WatchSchedule::new(Some(interval), Some(1));
    let retry_at = schedule.wake_deadline().unwrap() + interval;
    schedule.defer(change("first.rs"), retry_at);
    assert_eq!(schedule.wake_deadline(), Some(retry_at));

    let mut refresh = |_: &WatchChangeBatch| panic!("the retry is still pending");
    assert!(!schedule
        .refresh(
            change("second.rs"),
            false,
            &WatchLoopHooks::manual(),
            &mut refresh
        )
        .unwrap());
    let pending = schedule.pending.as_mut().unwrap();
    assert_eq!(pending.batch.paths.len(), 2);
    assert_eq!(pending.retry_at, retry_at);
    pending.retry_at = Instant::now();

    let mut refresh = |batch: &WatchChangeBatch| {
        assert!(batch.full_rescan);
        assert_eq!(batch.event_count, 2);
        Ok(true)
    };
    assert!(schedule
        .refresh(
            WatchChangeBatch::default(),
            false,
            &WatchLoopHooks::manual(),
            &mut refresh
        )
        .unwrap());
    assert!(schedule.pending.is_none());
    assert!(schedule.wake_deadline().unwrap() < retry_at);
}
