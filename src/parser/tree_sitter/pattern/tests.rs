use super::*;
use std::time::Duration;

#[test]
fn evicts_the_least_recently_used_tree_and_bypasses_oversize() {
    let pattern = Pattern::compile("rust", "(identifier) @id").unwrap();
    let mut cache = Cache::new(11000);
    let control = Control {
        deadline: Instant::now() + Duration::from_secs(10),
        cancelled: &AtomicBool::new(false),
    };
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
