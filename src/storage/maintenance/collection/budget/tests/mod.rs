use super::*;
use std::time::Duration;

#[test]
fn dc_memory_box_alignment_exact_charge_and_drop_order() {
    #[repr(align(256))]
    struct Aligned(u64);
    let memory = CleanupMemory::new(8192).unwrap();
    let before = memory.used();
    let mut value = MemoryBox::new(Aligned(7), &memory).unwrap();
    assert_eq!((&*value as *const Aligned as usize) % 256, 0);
    assert_eq!(memory.used() - before, std::mem::size_of::<Aligned>());
    value.0 = 9;
    assert_eq!(value.0, 9);
    drop(value);
    assert_eq!(memory.used(), before);
    struct Check<'a>(&'a CleanupMemory, usize);
    impl Drop for Check<'_> {
        fn drop(&mut self) {
            assert!(self.0.used() >= self.1 + std::mem::size_of::<Self>());
        }
    }
    drop(MemoryBox::new(Check(&memory, before), &memory).unwrap());
    assert_eq!(memory.used(), before);
}
#[test]
fn dc_memory_box_fieldwise_large_initialization_is_charged_and_drops_once() {
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    let before = memory.used();
    let drops = std::cell::Cell::new(0);
    struct Chunk<'a> {
        bytes: [u8; 64 * 1024],
        drops: &'a std::cell::Cell<usize>,
    }
    impl Drop for Chunk<'_> {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    let mut uninit = MemoryBox::<Chunk<'_>>::new_uninit(&memory).unwrap();
    assert_eq!(memory.used() - before, std::mem::size_of::<Chunk<'_>>());
    let pointer = uninit.as_mut_ptr();
    // SAFETY: each field is initialized directly; no reference to invalid T
    // or temporary large aggregate is constructed before assume_init.
    unsafe {
        std::ptr::addr_of_mut!((*pointer).bytes)
            .cast::<u8>()
            .write_bytes(7, 64 * 1024);
        std::ptr::addr_of_mut!((*pointer).drops).write(&drops);
    }
    let initialized = unsafe { uninit.assume_init() };
    assert_eq!(initialized.bytes[65535], 7);
    assert_eq!(drops.get(), 0);
    drop(initialized);
    assert_eq!(drops.get(), 1);
    assert_eq!(memory.used(), before);
    drop(MemoryBox::<Chunk<'_>>::new_uninit(&memory).unwrap());
    assert_eq!(drops.get(), 1);
    assert_eq!(memory.used(), before);
}
#[test]
fn dc_memory_box_into_inner_transfers_drop_once_and_releases_exact_charge() {
    let memory = CleanupMemory::new(4096).unwrap();
    let before = memory.used();
    let drops = std::cell::Cell::new(0);
    struct Owned<'a>(&'a std::cell::Cell<usize>);
    impl Drop for Owned<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let value = MemoryBox::new(Owned(&drops), &memory).unwrap();
    assert_eq!(memory.used(), before + std::mem::size_of::<Owned<'_>>());
    let actual = value.into_inner();
    assert_eq!(memory.used(), before);
    assert_eq!(drops.get(), 0);
    drop(actual);
    assert_eq!(drops.get(), 1);
    let zst = MemoryBox::new((), &memory).unwrap();
    let () = zst.into_inner();
    assert_eq!(memory.used(), before);
}
#[test]
fn dc_memory_box_failed_reservation_and_panicking_pointee_release() {
    let memory = CleanupMemory::new(128).unwrap();
    let before = memory.used();
    assert!(matches!(
        MemoryBox::new([0u8; 256], &memory),
        Err(ResourceLimit::CeilingExceeded)
    ));
    assert_eq!(memory.used(), before);
    struct Panics(u8);
    impl Drop for Panics {
        fn drop(&mut self) {
            let _ = self.0;
            panic!("expected pointee panic");
        }
    }
    let owned = MemoryBox::new(Panics(1), &memory).unwrap();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(owned))).is_err());
    assert_eq!(memory.used(), before);
    let zero = MemoryBox::new((), &memory).unwrap();
    assert_eq!(memory.used(), before);
    drop(zero);
}

#[test]
fn dc_memory_work_types_cross_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<CleanupMemory>();
    send_sync::<MemoryReservation>();
    send_sync::<ReservedBytes>();
}

#[test]
fn dc_memory_checks_layout_overflow_and_duplicate_buffers() {
    assert!(matches!(
        CleanupMemory::new(0),
        Err(ResourceLimit::CeilingExceeded)
    ));
    let memory = CleanupMemory::new(usize::MAX).unwrap();
    assert_eq!(memory.limit(), usize::MAX);
    let floor = memory.used();
    assert!(matches!(
        memory.reserve(usize::MAX),
        Err(ResourceLimit::ArithmeticOverflow)
    ));
    let a = memory.reserve(100).unwrap().bytes(100).unwrap();
    let b = memory.reserve(100).unwrap().bytes(100).unwrap();
    assert_eq!(memory.used(), floor + 200);
    assert_eq!(a.reserved_bytes(), 100);
    drop(a);
    assert_eq!(memory.used(), floor + 100);
    drop(b);
    assert_eq!(memory.used(), floor);
    let memory = CleanupMemory::new(floor + 20).unwrap();
    let _a = memory.reserve(11).unwrap().bytes(11).unwrap();
    assert!(matches!(
        memory.reserve(10),
        Err(ResourceLimit::CeilingExceeded)
    ));
}

#[test]
fn dc_memory_split_failure_and_account_lifetime() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    let mut reservation = memory.reserve(20).unwrap();
    assert!(reservation.split(21).is_err());
    let child = reservation.split(8).unwrap();
    assert_eq!(reservation.remaining(), 12);
    assert_eq!(memory.used(), floor + 20);
    assert!(child.bytes(9).is_err());
    assert_eq!(memory.used(), floor + 12);
    let mut bytes = reservation.bytes(12).unwrap();
    bytes.as_mut_slice()[11] = 42;
    assert_eq!(bytes.as_slice()[11], 42);
    drop(memory);
    drop(bytes); // Buffer owns the last account reference.
}

#[test]
fn dc_memory_simultaneous_reservations_share_one_ceiling() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
    std::thread::scope(|scope| {
        for _ in 0..2 {
            let account = memory.clone();
            let barrier = barrier.clone();
            scope.spawn(move || {
                let _bytes = account.reserve(1024).unwrap().bytes(1024).unwrap();
                barrier.wait();
                barrier.wait();
            });
        }
        barrier.wait();
        assert_eq!(memory.used(), floor + 2048);
        assert!(memory.reserve(4096 - floor - 2048 + 1).is_err());
        barrier.wait();
    });
    assert_eq!(memory.used(), floor);
    assert_eq!(memory.peak(), floor + 2048);
}

#[test]
fn dc_grant_zero_entry101_deadline_and_atomic_transition() {
    let mut zero = MutationGrant::for_test(0, Duration::from_secs(1));
    let mut effects = 0;
    if zero.take_entry().is_ok() {
        effects += 1;
    }
    assert_eq!(effects, 0);
    let mut grant = MutationGrant::start();
    grant.take_entries(99).unwrap();
    assert_eq!(grant.take_entries(2), Err(GrantExhausted::Entries));
    assert_eq!(grant.remaining_entries(), 1);
    grant.take_entry().unwrap();
    assert_eq!(grant.check_time(), Ok(()));
    assert_eq!(grant.take_entry(), Err(GrantExhausted::Entries));
    let mut expired = MutationGrant::for_test(100, Duration::ZERO);
    assert_eq!(expired.take_entry(), Err(GrantExhausted::Time));
    assert_eq!(expired.remaining_entries(), 100);
}
