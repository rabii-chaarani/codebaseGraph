use super::coalescing::{MaintenanceScheduler, DEFAULT_INTERVAL};
use super::*;
use crate::storage::maintenance::collection::budget::{
    CleanupMemory, MemoryReservation, MutationGrant,
};
use std::{sync::Arc, thread, time::Duration};

pub(super) struct OpenAdmission;
impl MaintenanceAdmission for OpenAdmission {
    type Permit = ();
    fn try_acquire(&self) -> Option<()> {
        Some(())
    }
    fn stop_admission(&self) {}
}

// Drivers which never submit work must not enter the mutation phase.
macro_rules! prepare_only {
    ($driver:ty, |$this:ident, $cancel:pat_param| $body:block) => {
        impl MaintenanceDriver for $driver {
            type Work = ();

            fn prepare(
                &mut $this,
                _: TargetBinding,
                $cancel: &Cancellation<'_>,
                _: &CleanupMemory,
            ) -> Result<Option<()>, DriverError> $body

            fn mutate(
                &mut self,
                _: &(),
                _: &mut crate::storage::maintenance::collection::budget::MutationGrant,
                _: Option<&LegacyQuiescenceConfirmation<'_>>,
            ) -> Result<AttemptOutcome, DriverError> {
                unreachable!()
            }
        }
    };
}
pub(super) use prepare_only;
pub(super) struct NeverCreated;
prepare_only!(NeverCreated, |self, _| { unreachable!() });

#[test]
fn queued_confirmation_keeps_request_time_source_after_pair_replacement() {
    let root = crate::test_paths::unique_temp_dir("confirmation-source-version");
    let state = root.join(".codebaseGraph");
    std::fs::create_dir_all(&state).unwrap();
    let target = crate::storage::inventory::MaintenanceTarget {
        repository_root: root.clone(),
        state_root: state.clone(),
        storage_root: None,
        direct_pair: None,
        config_path: None,
    };
    let pair = crate::storage::inventory::default_direct(&target);
    std::fs::write(&pair.database, b"old database incarnation").unwrap();
    std::fs::write(&pair.manifest, b"old manifest incarnation").unwrap();
    let request_target = target.clone();
    let current_target = target.clone();
    let prepare_pair = pair.clone();
    let snapshot = with_claimed_legacy_confirmation(
        Some(&request_target),
        Arc::new(crate::coordinator::ExecutionDispatcher::default()),
        move |memory,
              _,
              _: Option<
            crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource,
        >| {
            // A real new pair is published AFTER the operator source pins
            // were captured, before that queued demand can be claimed.
            let database = prepare_pair.database.with_extension("replacement");
            let manifest = prepare_pair.manifest.with_extension("replacement");
            std::fs::write(&database, b"fresh database incarnation").unwrap();
            std::fs::write(&manifest, b"fresh manifest incarnation").unwrap();
            std::fs::rename(database, &prepare_pair.database).unwrap();
            std::fs::rename(manifest, &prepare_pair.manifest).unwrap();
            let current = crate::storage::maintenance::lifecycle::admission::capture_legacy_confirmation_source(
                &current_target,
                memory,
            )
            .unwrap();
            Ok((TargetBinding([73; 32]), current))
        },
        move |current, token, _| {
            let token = token.expect("the dispatcher must claim the actual queued request");
            assert!(token.source().is_some());
            assert_ne!(token.source(), Some(current));
            Ok(AttemptOutcome::Complete)
        },
    );
    assert_eq!(
        snapshot.last_attempt.unwrap().outcome,
        AttemptOutcome::Complete
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn dc_scheduler_sustained_requests_do_not_slide_due_or_lose_inflight_demand() {
    let mut scheduler = MaintenanceScheduler::new(DEFAULT_INTERVAL);
    assert_eq!(scheduler.begin(Duration::ZERO), Some((1, 0)));
    for second in 1..=60 {
        scheduler.request(Trigger::Health);
        if second < 60 {
            assert!(scheduler.begin(Duration::from_secs(second)).is_none());
        }
    }
    let (bits, sequence) = scheduler.begin(Duration::from_secs(60)).unwrap();
    assert_eq!(bits, Trigger::Health as u8);
    assert_eq!(sequence, 60);
    // A request during preparation survives completion of this attempt.
    scheduler.request(Trigger::Completion);
    scheduler.complete(Duration::from_secs(61), AttemptOutcome::Complete);
    assert!(scheduler.begin(Duration::from_secs(120)).is_none());
    assert_eq!(scheduler.begin(Duration::from_secs(121)), Some((2, 61)));
}

#[test]
fn dc_scheduler_idle_busy_error_and_continuation_are_paced() {
    let mut scheduler = MaintenanceScheduler::new(DEFAULT_INTERVAL);
    for (step, outcome) in [
        AttemptOutcome::Complete,
        AttemptOutcome::Deferred,
        AttemptOutcome::Failed(DriverError::Preparation),
        AttemptOutcome::Pending,
    ]
    .into_iter()
    .enumerate()
    {
        let now = Duration::from_secs(step as u64 * 60);
        assert!(scheduler.begin(now).is_some());
        scheduler.complete(now, outcome);
        assert!(scheduler.begin(now + Duration::from_secs(59)).is_none());
    }
    assert_eq!(
        scheduler.begin(Duration::from_secs(240)).unwrap().0,
        Trigger::Continuation as u8
    );
}

struct NoAdmission;
impl MaintenanceAdmission for NoAdmission {
    type Permit = ();
    fn try_acquire(&self) -> Option<()> {
        Some(())
    }
    fn stop_admission(&self) {}
}
struct StartupBindingDriver {
    desired: TargetBinding,
    prepares: usize,
    callbacks: std::sync::mpsc::Sender<(TargetBinding, usize)>,
}
impl MaintenanceDriver for StartupBindingDriver {
    type Work = TargetBinding;
    fn desired_binding(&self) -> Option<TargetBinding> {
        Some(self.desired)
    }
    fn prepare(
        &mut self,
        binding: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<TargetBinding>, DriverError> {
        self.prepares += 1;
        if self.prepares == 1 {
            self.desired = TargetBinding([82; 32]);
            return Ok(None);
        }
        Ok(Some(binding))
    }
    fn mutate(
        &mut self,
        work: &TargetBinding,
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        self.callbacks.send((*work, self.prepares)).unwrap();
        Ok(AttemptOutcome::Complete)
    }
}

#[test]
fn dc_driver_resolved_startup_binding_runs_actual_dispatcher_without_default_cooldown() {
    let (callbacks, received) = std::sync::mpsc::channel();
    // Use the actual 60-second runtime interval and dispatcher. The first
    // callback resolves binding only; the second must enter real admission
    // promptly, while ordinary subsequent Health requests remain paced.
    let mut runtime = MaintenanceRuntime::start(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([0; 32]),
        Arc::new(crate::coordinator::ExecutionDispatcher::default()),
        move |_| {
            Ok(StartupBindingDriver {
                desired: TargetBinding([0; 32]),
                prepares: 0,
                callbacks,
            })
        },
    )
    .unwrap();
    let callback = received.recv_timeout(Duration::from_secs(3));
    let health = if callback.is_ok() {
        runtime.handle().request(Trigger::Health, None);
        Some(received.recv_timeout(Duration::from_millis(100)))
    } else {
        None
    };
    // Stop before asserting so a failed handoff never leaves a worker
    // sleeping through the default cooldown or blocks cleanup on failure.
    runtime.stop_and_join();
    assert_eq!(callback.unwrap(), (TargetBinding([82; 32]), 2));
    assert!(matches!(
        health,
        Some(Err(std::sync::mpsc::RecvTimeoutError::Timeout))
    ));
}

struct PausedDriver {
    entered: std::sync::mpsc::Sender<()>,
    release: std::sync::mpsc::Receiver<()>,
    _retained: MemoryReservation,
}
prepare_only!(PausedDriver, |self, cancellation| {
    self.entered.send(()).unwrap();
    self.release.recv().unwrap();
    assert!(cancellation.is_cancelled());
    Ok(None)
});

#[test]
fn dc_driver_one_account_covers_rebind_snapshots_and_retained_handle_lifetime() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let floor = memory.used();
    let (entered, enter_rx) = std::sync::mpsc::channel();
    let (release_tx, release) = std::sync::mpsc::channel();
    let mut runtime = MaintenanceRuntime::start(
        memory.clone(),
        TargetBinding([1; 32]),
        NoAdmission,
        move |memory| {
            Ok(PausedDriver {
                entered,
                release,
                _retained: memory.reserve(512).unwrap(),
            })
        },
    )
    .unwrap();
    enter_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let handle = runtime.handle();
    let used = memory.used();
    for value in 2..=100 {
        let clone = handle.clone();
        clone.rebind(TargetBinding([value; 32]));
        clone.request(Trigger::Health, None);
        assert_eq!(clone.snapshot().binding, TargetBinding([value; 32]));
        assert_eq!(memory.used(), used); // fixed-copy control, no DTO allocations
    }
    runtime.request_stop();
    release_tx.send(()).unwrap();
    runtime.stop_and_join();
    assert_eq!(memory.used(), used - 512); // driver disposed, mailbox still alive
    drop(runtime);
    assert!(memory.used() > floor); // a handle does not escape its account
    drop(handle);
    assert_eq!(memory.used(), floor);
    assert!(memory.peak() <= memory.limit());
}

struct CompletionWork {
    disposing: std::sync::mpsc::Sender<()>,
    release: std::sync::mpsc::Receiver<()>,
}
impl Drop for CompletionWork {
    fn drop(&mut self) {
        self.disposing.send(()).unwrap();
        self.release.recv().unwrap();
    }
}
struct CompletionDriver(Option<CompletionWork>);
impl MaintenanceDriver for CompletionDriver {
    type Work = CompletionWork;
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<CompletionWork>, DriverError> {
        Ok(self.0.take())
    }
    fn mutate(
        &mut self,
        _: &CompletionWork,
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        Ok(AttemptOutcome::Complete)
    }
}

#[test]
fn dc_driver_transient_wait_observes_completed_disposal_and_factory_failure() {
    let (disposing, disposing_rx) = std::sync::mpsc::channel();
    let (release_tx, release) = std::sync::mpsc::channel();
    let mut runtime = MaintenanceRuntime::start(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        NoAdmission,
        move |_| {
            Ok(CompletionDriver(Some(CompletionWork {
                disposing,
                release,
            })))
        },
    )
    .unwrap();
    disposing_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let handle = runtime.handle();
    assert!(handle.snapshot().last_attempt.is_none());
    let waiter = thread::spawn(move || handle.wait_for_first_attempt());
    release_tx.send(()).unwrap();
    let snapshot = waiter.join().unwrap();
    assert_eq!(
        snapshot.last_attempt.unwrap().outcome,
        AttemptOutcome::Complete
    );
    assert!(!snapshot.running);
    runtime.stop_and_join();

    let mut failed = MaintenanceRuntime::start::<CompletionDriver, _>(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([2; 32]),
        NoAdmission,
        |_| Err(DriverError::Panicked),
    )
    .unwrap();
    let snapshot = failed.handle().wait_for_first_attempt();
    assert_eq!(snapshot.liveness, DriverLiveness::Failed);
    assert_eq!(snapshot.failure, Some(DriverError::Panicked));
    assert!(snapshot.last_attempt.is_none());
    failed.stop_and_join();
}

struct ConfirmDriver {
    prepared: std::sync::mpsc::Sender<()>,
    prepare_release: std::sync::mpsc::Receiver<()>,
    mutated: std::sync::mpsc::Sender<bool>,
    mutate_release: std::sync::mpsc::Receiver<()>,
}
impl MaintenanceDriver for ConfirmDriver {
    type Work = ();
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<()>, DriverError> {
        self.prepared.send(()).unwrap();
        self.prepare_release
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        Ok(Some(()))
    }
    fn requires_legacy_confirmation(&self, _: &()) -> bool {
        true
    }
    fn mutate(
        &mut self,
        _: &(),
        _: &mut MutationGrant,
        confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        if let Some(confirmation) = confirmation {
            assert_eq!(confirmation.binding_digest(), [1; 32]);
            assert_eq!(confirmation.generation(), 0);
        }
        self.mutated.send(confirmation.is_some()).unwrap();
        self.mutate_release
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        Ok(AttemptOutcome::Complete)
    }
}

#[test]
fn dc_driver_confirmation_arriving_inflight_survives_prior_completion() {
    let (prepared, prepare_rx) = std::sync::mpsc::channel();
    let (prepare_tx, prepare_release) = std::sync::mpsc::channel();
    let (mutated, mutate_rx) = std::sync::mpsc::channel();
    let (mutate_tx, mutate_release) = std::sync::mpsc::channel();
    let mut runtime = MaintenanceRuntime::start_with_interval(
        CleanupMemory::new(1024 * 1024).unwrap(),
        TargetBinding([1; 32]),
        NoAdmission,
        move |_| {
            Ok(ConfirmDriver {
                prepared,
                prepare_release,
                mutated,
                mutate_release,
            })
        },
        Duration::from_millis(1),
    )
    .unwrap();
    let handle = runtime.handle();
    prepare_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    handle.request(Trigger::Health, Some(TargetBinding([1; 32])));
    prepare_tx.send(()).unwrap();
    // A new confirmation arrived after preparation captured its source
    // version. Preserve it for fresh preparation instead of claiming stale
    // work; the deferred callback must not consume that demand.
    prepare_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(
        handle.snapshot().last_attempt.unwrap().outcome,
        AttemptOutcome::Deferred
    );
    assert!(handle.snapshot().pending);
    assert!(matches!(
        mutate_rx.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Empty)
    ));
    prepare_tx.send(()).unwrap();
    assert!(mutate_rx.recv_timeout(Duration::from_secs(5)).unwrap());
    // Gate already took the first demand. New true belongs to the next gate.
    handle.request(Trigger::Health, Some(TargetBinding([1; 32])));
    handle.request(Trigger::Health, None);
    mutate_tx.send(()).unwrap();
    prepare_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(handle.snapshot().pending);
    prepare_tx.send(()).unwrap();
    assert!(mutate_rx.recv_timeout(Duration::from_secs(5)).unwrap());
    runtime.request_stop();
    mutate_tx.send(()).unwrap();
    runtime.stop_and_join();
    assert_eq!(
        handle.request(Trigger::Health, Some(TargetBinding([1; 32]))),
        RequestDisposition::Stopped
    );
}
