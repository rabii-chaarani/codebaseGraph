use super::storage::maintenance::collection::budget::CleanupMemory;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
pub fn concurrent_checks() {
    for _ in 0..16 {
        check();
    }
}
fn check() {
    let discovery = CleanupMemory::new(4096).unwrap();
    let floor = discovery.used();
    drop(discovery);
    let memory = CleanupMemory::new(floor + 257).unwrap();
    let start = Barrier::new(3);
    let held = Barrier::new(3);
    let release = Barrier::new(3);
    let successes = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| race(&memory, &start, &held, &release, &successes));
        }
        start.wait();
        held.wait();
        let count = successes.load(Ordering::SeqCst);
        let used = memory.used();
        release.wait();
        assert_eq!(count, 1);
        assert_eq!(used, floor + 257);
    });
    assert_eq!(memory.used(), floor);
    assert_eq!(memory.peak(), floor + 257);
}
fn race(
    memory: &CleanupMemory,
    start: &Barrier,
    held: &Barrier,
    release: &Barrier,
    successes: &AtomicUsize,
) {
    start.wait();
    let reservation = memory.reserve(257).ok();
    if reservation.is_some() {
        successes.fetch_add(1, Ordering::SeqCst);
    }
    held.wait();
    release.wait();
    drop(reservation);
}
