use super::*;
use std::sync::mpsc;
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    thread,
    time::{Duration, Instant},
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
struct Admission;
impl MaintenanceAdmission for Admission {
    type Permit = ();
    fn try_acquire(&self) -> Option<()> {
        Some(())
    }
    fn stop_admission(&self) {}
}
struct PreparePanic {
    attempts: usize,
    second: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
}
impl MaintenanceDriver for PreparePanic {
    type Work = ();
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<()>, DriverError> {
        self.attempts += 1;
        if self.attempts == 1 {
            return Ok(None);
        }
        self.second.send(()).unwrap();
        self.release.recv().unwrap();
        panic!("independent prepare failure");
    }
    fn mutate(
        &mut self,
        _: &(),
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        unreachable!()
    }
}
#[test]
fn independent_outer_panic_preserves_prior_success() {
    let (second, second_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let mut runtime = MaintenanceRuntime::start_with_interval(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        Admission,
        move |_| {
            Ok(PreparePanic {
                attempts: 0,
                second,
                release: release_rx,
            })
        },
        Duration::from_millis(1),
    )
    .unwrap();
    let handle = runtime.handle();
    second_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let before = handle.snapshot();
    assert_eq!(
        before.last_attempt.unwrap().outcome,
        AttemptOutcome::Complete
    );
    handle.rebind(TargetBinding([2; 32]));
    release.send(()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while handle.snapshot().liveness != DriverLiveness::Failed {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    let after = handle.snapshot();
    runtime.stop_and_join();
    println!("prior_success_before={before:?}\nafter_different_generation_prepare_panic={after:?}");
    assert_eq!(after.last_attempt.unwrap().binding, TargetBinding([1; 32]));
    assert_eq!(
        after.last_attempt.unwrap().outcome,
        AttemptOutcome::Complete
    );
    assert_eq!(before.last_attempt, after.last_attempt);
}
struct SlowDriverDrop {
    prepared: mpsc::Sender<()>,
    prepare_release: mpsc::Receiver<()>,
    drop_enter: mpsc::Sender<()>,
    drop_release: mpsc::Receiver<()>,
}
impl MaintenanceDriver for SlowDriverDrop {
    type Work = ();
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<()>, DriverError> {
        self.prepared.send(()).unwrap();
        self.prepare_release.recv().unwrap();
        Ok(None)
    }
    fn mutate(
        &mut self,
        _: &(),
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        unreachable!()
    }
}
impl Drop for SlowDriverDrop {
    fn drop(&mut self) {
        self.drop_enter.send(()).unwrap();
        self.drop_release.recv().unwrap();
    }
}
#[test]
fn independent_stopping_lasts_until_driver_disposal_finishes() {
    let (prepared, prepared_rx) = mpsc::channel();
    let (prepare_release, prepare_rx) = mpsc::channel();
    let (drop_enter, drop_enter_rx) = mpsc::channel();
    let (drop_release, drop_release_rx) = mpsc::channel();
    let mut runtime = MaintenanceRuntime::start(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        Admission,
        move |_| {
            Ok(SlowDriverDrop {
                prepared,
                prepare_release: prepare_rx,
                drop_enter,
                drop_release: drop_release_rx,
            })
        },
    )
    .unwrap();
    let handle = runtime.handle();
    prepared_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    runtime.request_stop();
    prepare_release.send(()).unwrap();
    drop_enter_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let observed = handle.snapshot();
    let (joined, joined_rx) = mpsc::channel();
    let joiner = thread::spawn(move || {
        runtime.stop_and_join();
        joined.send(()).unwrap();
    });
    assert!(joined_rx.try_recv().is_err());
    println!("during_blocked_driver_drop={observed:?}; join_is_pending=true");
    drop_release.send(()).unwrap();
    joined_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    joiner.join().unwrap();
    assert_eq!(observed.liveness, DriverLiveness::Stopping);
}

struct DropPanic;
impl MaintenanceDriver for DropPanic {
    type Work = ();
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<()>, DriverError> {
        Ok(None)
    }
    fn mutate(
        &mut self,
        _: &(),
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        unreachable!()
    }
}
impl Drop for DropPanic {
    fn drop(&mut self) {
        panic!("fixture driver destructor");
    }
}

#[test]
fn dc_driver_destructor_panic_preserves_success_and_runtime_drop_can_join_while_unwinding() {
    let runtime = MaintenanceRuntime::start(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        Admission,
        |_| Ok(DropPanic),
    )
    .unwrap();
    let handle = runtime.handle();
    let deadline = Instant::now() + Duration::from_secs(5);
    while handle.snapshot().last_attempt.is_none() {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    let successful = handle.snapshot().last_attempt;
    let unwind = catch_unwind(AssertUnwindSafe(move || {
        let _runtime = runtime;
        panic!("fixture caller unwinds through Runtime::drop");
    }));
    assert!(unwind.is_err());
    assert_eq!(handle.snapshot().liveness, DriverLiveness::Failed);
    assert_eq!(handle.snapshot().failure, Some(DriverError::Panicked));
    assert_eq!(handle.snapshot().last_attempt, successful);
    assert_eq!(successful.unwrap().outcome, AttemptOutcome::Complete);
}

#[test]
fn dc_driver_factory_panic_records_failure_without_inventing_attempt() {
    let mut runtime = MaintenanceRuntime::start::<DropPanic, _>(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        Admission,
        |_| panic!("fixture factory before preparation"),
    )
    .unwrap();
    let handle = runtime.handle();
    let deadline = Instant::now() + Duration::from_secs(5);
    while handle.snapshot().liveness != DriverLiveness::Failed {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    runtime.stop_and_join();
    assert_eq!(handle.snapshot().last_attempt, None);
    assert_eq!(handle.snapshot().failure, Some(DriverError::Panicked));
}
