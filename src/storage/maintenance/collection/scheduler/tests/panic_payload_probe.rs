use super::tests::NeverCreated as Driver;
use super::tests::OpenAdmission as Admission;
use super::*;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::{
    thread,
    time::{Duration, Instant},
};
struct Payload;
impl Drop for Payload {
    fn drop(&mut self) {
        panic!("independent payload destructor panic");
    }
}
#[test]
fn independent_panicking_factory_payload_publishes_terminal_failure() {
    let mut runtime = MaintenanceRuntime::start::<Driver, _>(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        Admission,
        |_| std::panic::panic_any(Payload),
    )
    .unwrap();
    let handle = runtime.handle();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !runtime.worker_is_finished() {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    runtime.stop_and_join();
    let observed = handle.snapshot();
    println!("after_joined_panicking_panic_payload={observed:?}");
    assert_eq!(observed.failure, Some(DriverError::Panicked));
    assert_eq!(observed.liveness, DriverLiveness::Failed);
}
