use super::storage::maintenance::collection::budget::{CleanupMemory, ResourceLimit};
use super::watch::*;
use std::sync::atomic::Ordering;
pub fn allocation_checks() {
    failures();
    charges();
    bounds();
    split();
}
fn failures() {
    FAIL_NEXT.store(true, Ordering::SeqCst);
    assert!(matches!(
        CleanupMemory::new(4096),
        Err(ResourceLimit::AllocationFailed)
    ));
    assert!(!FAIL_NEXT.load(Ordering::SeqCst));
    let memory = CleanupMemory::new(8192).unwrap();
    let floor = memory.used();
    FAIL_NEXT.store(true, Ordering::SeqCst);
    assert!(matches!(
        memory.reserve(513).unwrap().bytes(513),
        Err(ResourceLimit::AllocationFailed)
    ));
    assert!(!FAIL_NEXT.load(Ordering::SeqCst));
    assert_eq!(memory.used(), floor);
}
fn charges() {
    let memory = CleanupMemory::new(8192).unwrap();
    let floor = memory.used();
    assert!(WATCH_MEMORY.set(memory.clone()).is_ok());
    WATCH_BYTES.store(512, Ordering::SeqCst);
    WATCH_CHARGE.store(floor + 512, Ordering::SeqCst);
    let mut bytes = memory.reserve(512).unwrap().bytes(512).unwrap();
    assert!(bytes.as_slice().iter().all(|b| *b == 0));
    bytes.as_mut_slice().fill(42);
    assert!(bytes.as_slice().iter().all(|b| *b == 42));
    drop(bytes);
    WATCH_BYTES.store(0, Ordering::SeqCst);
    assert_eq!(OBSERVED_ALLOC.load(Ordering::SeqCst), 1);
    assert_eq!(OBSERVED_FREE.load(Ordering::SeqCst), 1);
    assert!(!WRONG_CHARGE.load(Ordering::SeqCst));
    assert_eq!(memory.used(), floor);
    let zero = memory.reserve(0).unwrap().bytes(0).unwrap();
    assert!(zero.as_slice().is_empty());
    drop(zero);
}
fn bounds() {
    let memory = CleanupMemory::new(usize::MAX).unwrap();
    let floor = memory.used();
    assert!(matches!(
        memory
            .reserve(isize::MAX as usize + 1)
            .unwrap()
            .bytes(isize::MAX as usize + 1),
        Err(ResourceLimit::ArithmeticOverflow)
    ));
    assert_eq!(memory.used(), floor);
    assert!(matches!(
        memory.reserve(usize::MAX),
        Err(ResourceLimit::ArithmeticOverflow)
    ));
}
fn split() {
    let memory = CleanupMemory::new(usize::MAX).unwrap();
    let mut reservation = memory.reserve(100).unwrap();
    let zero = reservation.split(0).unwrap();
    let child = reservation.split(100).unwrap();
    assert_eq!(reservation.remaining(), 0);
    assert_eq!(child.remaining(), 100);
    drop(memory);
    drop(zero);
    drop(reservation);
    let buffer = child.bytes(100).unwrap();
    std::thread::spawn(move || {
        assert_eq!(buffer.as_slice().len(), 100);
        drop(buffer);
    })
    .join()
    .unwrap();
}
