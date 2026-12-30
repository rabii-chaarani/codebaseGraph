use super::*;
use std::time::Duration;

#[test]
fn evicts_the_least_recently_used_tree_and_bypasses_oversize() {
    let pattern = Pattern::compile("rust", "(identifier) @id").unwrap();
    let mut cache = Cache::new(11000);
    let flag = AtomicBool::new(false);
    let control = Control::new(Instant::now() + Duration::from_secs(10), &flag);
    for key in ["a", "b", "a", "c", "a"] {
        cache.tree(key, &pattern, b"", &control).unwrap();
    }
    assert_eq!(cache.stats.hits, 2);
    assert_eq!(cache.stats.evictions, 1);
    let used = cache.stats.bytes;
    cache
        .tree("large", &pattern, &[b' '; 12000], &control)
        .unwrap();
    assert_eq!(cache.stats.bytes, used);
}

#[test]
fn native_stop_is_sticky_after_caller_resets_flag() {
    let cancelled = AtomicBool::new(true);
    let control = Control::new(Instant::now() + Duration::from_secs(5), &cancelled);
    assert!(control.stopped());
    cancelled.store(false, Ordering::Relaxed);
    assert!(control.check().is_err());
}
