use super::{DirectLayout, DirectStore, Fixture};
use crate::storage::locks::{try_open_existing_locked, LockMode, WriterLease};

#[cfg(windows)]
const ADMITTED: LockMode = LockMode::Exclusive;
#[cfg(unix)]
const ADMITTED: LockMode = LockMode::Shared;

pub(super) fn assert_admission(store: &DirectStore, layout: &DirectLayout) {
    assert_held(store.begin_read().unwrap(), layout, ADMITTED);
}

fn assert_held(lease: WriterLease, layout: &DirectLayout, expected: LockMode) {
    let path = layout.writer_lock_path();
    assert_eq!(lease.mode(), expected);
    assert!(lease.verifies(&path, expected).unwrap());
    let can_acquire = |mode| try_open_existing_locked(&path, mode).unwrap().is_some();
    assert_eq!(can_acquire(LockMode::Shared), expected == LockMode::Shared);
    assert!(!can_acquire(LockMode::Exclusive));
    drop(lease);
    assert!(can_acquire(LockMode::Shared));
    assert!(can_acquire(LockMode::Exclusive));
}

#[test]
fn direct_lock_admission_reports_the_held_mode() {
    let fixture = Fixture::new();
    let (_, layout) = fixture.direct();
    let store = DirectStore::new(layout.clone()).unwrap();
    assert_admission(&store, &layout);
}

#[test]
fn direct_lock_clean_coordinated_read_stays_shared() {
    let fixture = Fixture::new();
    let (_, layout) = fixture.direct();
    let store = DirectStore::new(layout.clone()).unwrap();
    assert_held(store.coordinated_read().unwrap(), &layout, LockMode::Shared);
}
