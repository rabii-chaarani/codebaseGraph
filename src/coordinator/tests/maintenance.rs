use super::*;

#[test]
fn maintenance_busy_health_is_rejected_before_dispatch_and_recovers_after_release() {
    let calls = Arc::new(AtomicU64::new(0));
    let execute_calls = Arc::clone(&calls);
    let root = temp_dir("maintenance-busy-health");
    let client = test_client(&root, move |operation_id, invocation, _context| {
        execute_calls.fetch_add(1, Ordering::Relaxed);
        Ok(test_response(operation_id, invocation))
    });
    let dispatcher = Arc::clone(
        &client
            .inner
            .route
            .lock()
            .unwrap()
            .owner
            .as_ref()
            .unwrap()
            .dispatcher,
    );
    let permit = dispatcher.try_acquire_maintenance().unwrap();

    thread::scope(|scope| {
        let (release, released) = std::sync::mpsc::channel::<()>();
        let maintenance = scope.spawn(move || {
            // Sender drop also releases the permit if an assertion unwinds.
            let _ = released.recv();
            drop(permit);
        });
        let busy = client
            .execute_invocation("health", &test_invocation())
            .unwrap_err();
        assert_eq!(busy.code, "graph_busy");
        assert!(busy.retryable);
        assert_eq!(calls.load(Ordering::Relaxed), 0);

        release.send(()).unwrap();
        maintenance.join().unwrap();
        let response = client
            .execute_invocation("health", &test_invocation())
            .unwrap();
        assert_eq!(response.operation, "health");
        assert_eq!(response.payload["ok"], true);
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    });
    drop(client);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn maintenance_permit_blocks_real_execution_until_actual_drop() {
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    let permit = dispatcher.try_acquire_maintenance().unwrap();
    assert!(dispatcher.active());
    assert!(dispatcher.try_acquire_maintenance().is_none());
    let rejected = dispatcher.try_submit(maintenance_test_job()).unwrap_err();
    assert!(dispatcher.active());
    drop(permit);
    assert!(!dispatcher.active());
    dispatcher.try_submit(*rejected).unwrap();
    // Taking the queued job does not release actual operation ownership.
    let job = dispatcher.take().unwrap();
    assert!(dispatcher.try_acquire_maintenance().is_none());
    drop(job);
    assert!(dispatcher.try_acquire_maintenance().is_some());
}

#[test]
fn maintenance_cannot_bypass_queued_or_active_real_execution() {
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    dispatcher.try_submit(maintenance_test_job()).unwrap();
    assert!(dispatcher.try_acquire_maintenance().is_none());
    let job = dispatcher.take().unwrap();
    assert!(dispatcher.try_acquire_maintenance().is_none());
    drop(job);
    let permit = dispatcher.try_acquire_maintenance().unwrap();
    dispatcher.stop_admission();
    assert!(dispatcher.active());
    drop(permit);
    assert!(!dispatcher.active());
    assert!(dispatcher.try_acquire_maintenance().is_none());
    assert!(dispatcher.try_submit(maintenance_test_job()).is_err());
}

#[test]
fn maintenance_permit_is_exclusive_during_simultaneous_grant_requests() {
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    let start = Arc::new(std::sync::Barrier::new(9));
    let acquired = Arc::new(std::sync::Barrier::new(9));
    let release = Arc::new(std::sync::Barrier::new(9));
    let mut workers = Vec::new();
    for _ in 0..8 {
        let dispatcher = Arc::clone(&dispatcher);
        let start = Arc::clone(&start);
        let acquired = Arc::clone(&acquired);
        let release = Arc::clone(&release);
        workers.push(thread::spawn(move || {
            start.wait();
            let permit = dispatcher.try_acquire_maintenance();
            let won = permit.is_some();
            acquired.wait();
            release.wait();
            drop(permit);
            won
        }));
    }
    start.wait();
    acquired.wait();
    assert!(dispatcher.active());
    release.wait();
    assert_eq!(
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .filter(|won| *won)
            .count(),
        1
    );
    assert!(!dispatcher.active());
}

#[test]
fn maintenance_panic_releases_slot_without_resurrecting_stopped_admission() {
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    let result = std::panic::catch_unwind({
        let dispatcher = Arc::clone(&dispatcher);
        move || {
            let _permit = dispatcher.try_acquire_maintenance().unwrap();
            dispatcher.stop_admission();
            panic!("fixture maintenance panic");
        }
    });
    assert!(result.is_err());
    assert!(!dispatcher.active());
    assert!(dispatcher.try_acquire_maintenance().is_none());
}

#[test]
fn four_reads_then_exclusive_and_bounded_waiters() {
    let dispatcher = Arc::new(ExecutionDispatcher::configured(Default::default()));
    for _ in 0..4 {
        dispatcher.try_submit(maintenance_test_job()).unwrap();
    }
    let mut writer = maintenance_test_job();
    writer.operation_id = "refresh".into();
    dispatcher.try_submit(writer).unwrap();
    for _ in 0..15 {
        dispatcher.try_submit(maintenance_test_job()).unwrap();
    }
    assert!(dispatcher.try_submit(maintenance_test_job()).is_err());
    for _ in 0..4 {
        let (job, permit) = dispatcher.take().unwrap();
        assert_eq!(job.operation_id, "health");
        drop(permit);
    }
    let (job, permit) = dispatcher.take().unwrap();
    assert_eq!(job.operation_id, "refresh");
    assert!(dispatcher.try_acquire_maintenance().is_none());
    drop(permit);
    assert_eq!(dispatcher.take().unwrap().0.operation_id, "health");
}

#[test]
fn queue_byte_limit_rejects_before_waiting() {
    let dispatcher = Arc::new(ExecutionDispatcher::configured(
        crate::api::context::QueryExecution {
            max_queued_bytes: 1,
            ..Default::default()
        },
    ));
    let permit = dispatcher.try_acquire_maintenance().unwrap();
    assert!(dispatcher.try_submit(maintenance_test_job()).is_err());
    assert_eq!(dispatcher.report()["rejected"], 1);
    assert_eq!(dispatcher.report()["queued_bytes"], 0);
    drop(permit);
    assert!(dispatcher.idle());
}
#[test]
fn expiring_and_disconnected_waiters_return_byte_capacity() {
    let dispatcher = Arc::new(ExecutionDispatcher::configured(Default::default()));
    let permit = dispatcher.try_acquire_maintenance().unwrap();
    let mut expired = maintenance_test_job();
    expired.context = ExecutionContext::with_timeout(Instant::now(), Duration::ZERO);
    dispatcher.try_submit(expired).unwrap();
    let disconnected = maintenance_test_job();
    assert_eq!(disconnected.stream.peek(&mut [0]).unwrap(), 0);
    dispatcher.try_submit(disconnected).unwrap();
    assert!(dispatcher.report()["queued_bytes"].as_u64().unwrap() > 0);
    dispatcher.expire();
    let report = dispatcher.report();
    assert_eq!(report["queued_bytes"], 0);
    assert_eq!(report["expired"], 1);
    assert_eq!(report["cancelled"], 1);
    drop(permit);
    assert!(dispatcher.idle());
}
