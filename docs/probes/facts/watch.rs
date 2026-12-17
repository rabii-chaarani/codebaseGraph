use super::storage::maintenance::collection::budget::CleanupMemory;
use std::alloc::Layout;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
pub(super) static FAIL_NEXT: AtomicBool = AtomicBool::new(false);
pub(super) static WATCH_MEMORY: std::sync::OnceLock<CleanupMemory> = std::sync::OnceLock::new();
pub(super) static WATCH_CHARGE: AtomicUsize = AtomicUsize::new(0);
pub(super) static WATCH_BYTES: AtomicUsize = AtomicUsize::new(0);
pub(super) static OBSERVED_ALLOC: AtomicUsize = AtomicUsize::new(0);
pub(super) static OBSERVED_FREE: AtomicUsize = AtomicUsize::new(0);
pub(super) static WRONG_CHARGE: AtomicBool = AtomicBool::new(false);
pub(super) fn inspect_charge(layout: Layout, allocation: bool) {
    let Some(memory) = WATCH_MEMORY.get() else {
        return;
    };
    if layout.size() == WATCH_BYTES.load(Ordering::SeqCst) {
        if memory.used() != WATCH_CHARGE.load(Ordering::SeqCst) {
            WRONG_CHARGE.store(true, Ordering::SeqCst);
        }
        if allocation {
            OBSERVED_ALLOC.fetch_add(1, Ordering::SeqCst);
        } else {
            OBSERVED_FREE.fetch_add(1, Ordering::SeqCst);
        }
    }
}
