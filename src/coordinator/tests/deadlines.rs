use super::*;

#[test]
fn ping_stays_responsive_and_graph_requests_are_rejected_while_busy() {
    let (entered_tx, entered_rx, release_state) = execution_gate();
    let execute_release_state = Arc::clone(&release_state);
    let root = temp_dir("busy-dispatch");
    let client = test_client(&root, move |operation_id, invocation, _context| {
        if operation_id == "blocked" {
            let _ = entered_tx.send(());
            wait_for_release(&execute_release_state);
        }
        Ok(test_response(operation_id, invocation))
    });
    let release_guard = ReleaseGuard(release_state);

    let request_client = client.clone();
    let request =
        thread::spawn(move || request_client.execute_invocation("blocked", &test_invocation()));
    entered_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("blocked request should enter the execution worker");
    thread::sleep(Duration::from_millis(100));
    assert!(
        !request.is_finished(),
        "unbounded graph call must remain in flight"
    );
    assert_eq!(client.active_operation(), Some(true));
    client.ping().expect("Ping must bypass the graph executor");

    let busy = client
        .execute_invocation("later", &test_invocation())
        .unwrap_err();
    assert_eq!(busy.code, "graph_busy");
    assert!(busy.retryable);

    release_guard.release();
    assert_eq!(request.join().unwrap().unwrap().operation, "blocked");
    let idle_deadline = Instant::now() + Duration::from_secs(1);
    while client.active_operation() == Some(true) && Instant::now() < idle_deadline {
        thread::sleep(COORDINATOR_POLL_INTERVAL);
    }
    assert_eq!(client.active_operation(), Some(false));
    assert_eq!(
        client
            .execute_invocation("later", &test_invocation())
            .unwrap()
            .operation,
        "later"
    );
}

#[test]
fn caller_deadline_does_not_release_the_real_execution_permit() {
    let (entered_tx, entered_rx, release_state) = execution_gate();
    let execute_release_state = Arc::clone(&release_state);
    let calls = Arc::new(AtomicU64::new(0));
    let execute_calls = Arc::clone(&calls);
    let root = temp_dir("deadline-permit");
    let client = test_client(&root, move |operation_id, invocation, _context| {
        execute_calls.fetch_add(1, Ordering::Relaxed);
        if operation_id == "health" {
            let _ = entered_tx.send(());
            wait_for_release(&execute_release_state);
        }
        Ok(test_response(operation_id, invocation))
    });
    let release_guard = ReleaseGuard(release_state);

    let request_client = client.clone();
    let deadline = Instant::now() + Duration::from_millis(120);
    let request = thread::spawn(move || {
        request_client.execute_invocation_with_context(
            "health",
            &test_invocation(),
            ExecutionContext {
                deadline: Some(deadline),
                extended: false,
            },
        )
    });
    entered_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("deadline request should enter the execution worker");
    let error = request.join().unwrap().unwrap_err();
    assert_eq!(error.code, "deadline_exceeded");
    assert_eq!(client.active_operation(), Some(true));
    let busy = client
        .execute_invocation("after-timeout", &test_invocation())
        .unwrap_err();
    assert_eq!(busy.code, "graph_busy");
    assert_eq!(
        calls.load(Ordering::Relaxed),
        1,
        "busy work must not dispatch"
    );

    release_guard.release();
    let idle_deadline = Instant::now() + Duration::from_secs(1);
    while client.active_operation() == Some(true) && Instant::now() < idle_deadline {
        thread::sleep(COORDINATOR_POLL_INTERVAL);
    }
    assert_eq!(client.active_operation(), Some(false));
    assert_eq!(
        client
            .execute_invocation("after-timeout", &test_invocation())
            .unwrap()
            .operation,
        "after-timeout"
    );
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}

#[test]
fn drain_waits_for_active_execution_after_the_caller_times_out() {
    let (entered_tx, entered_rx, release_state) = execution_gate();
    let execute_release_state = Arc::clone(&release_state);
    let root = temp_dir("drain-active");
    let client = test_client(&root, move |operation_id, invocation, _context| {
        if operation_id == "health" {
            let _ = entered_tx.send(());
            wait_for_release(&execute_release_state);
        }
        Ok(test_response(operation_id, invocation))
    });
    let release_guard = ReleaseGuard(release_state);
    let request_client = client.clone();
    let request = thread::spawn(move || {
        request_client.execute_invocation_with_context(
            "health",
            &test_invocation(),
            ExecutionContext::with_timeout(Instant::now(), Duration::from_millis(100)),
        )
    });
    entered_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("deadline request should enter the execution worker");
    assert_eq!(
        request.join().unwrap().unwrap_err().code,
        "deadline_exceeded"
    );

    let drain_client = client.clone();
    let drain = thread::spawn(move || drain_client.drain_owned_operation());
    thread::sleep(Duration::from_millis(100));
    assert!(
        !drain.is_finished(),
        "drain must wait for native execution to finish"
    );
    release_guard.release();
    drain.join().unwrap();
    assert_eq!(client.active_operation(), Some(false));
}

#[test]
fn elapsed_receive_deadline_is_not_extended_by_trickled_frame_bytes() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        read_frame_until::<serde_json::Value>(
            &mut stream,
            Instant::now() + Duration::from_millis(150),
        )
    });
    let mut client = TcpStream::connect(endpoint).unwrap();
    let writer = thread::spawn(move || {
        for byte in br#"{"request":"slow"}"# {
            if client.write_all(&[*byte]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        let _ = client.write_all(b"\n");
    });
    let error = server.join().unwrap().unwrap_err();
    writer.join().unwrap();
    assert!(
        error.contains("timed out"),
        "unexpected read failure: {error}"
    );
}

#[test]
fn expired_request_received_as_trickled_bytes_never_dispatches() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let state = test_state(listener.local_addr().unwrap());
    let request = CoordinatorRequest {
        version: COORDINATOR_PROTOCOL_VERSION,
        token: state.token.clone(),
        timeout_ms: Some(50),
        read_budget_ms: None,
        command: CoordinatorCommand::Execute {
            operation_id: "health".to_string(),
            invocation: test_invocation(),
        },
    };
    let mut payload = serde_json::to_vec(&request).unwrap();
    payload.push(b'\n');
    let mut stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut accepted, _) = listener.accept().unwrap();
    // Start the budget at the actual accept, as the shipping server does.
    // Sleeping after connect allowed a delayed server to accept AFTER the
    // trickle delay and legitimately receive a still-live request.
    let accepted_at = Instant::now();
    let dispatcher = Arc::new(ExecutionDispatcher::default());
    let server_dispatcher = Arc::clone(&dispatcher);
    let registry = Arc::new(ConnectionRegistry::default());
    let connection = registry.register(&accepted).unwrap();
    let server = thread::spawn(move || {
        handle_connection_dispatch(
            &mut accepted,
            accepted_at,
            &state,
            &server_dispatcher,
            connection,
            Arc::new(|_: &str, invocation: OperationInvocation| Ok((invocation, None))),
        );
    });
    let split = payload.len() / 2;
    stream.write_all(&payload[..split]).unwrap();
    thread::sleep(Duration::from_millis(80));
    stream.write_all(&payload[split..]).unwrap();
    server.join().unwrap();
    // Inspect the actual dispatcher before an executor could consume a job.
    // An expired request must leave both its slot and queue untouched.
    assert!(
        dispatcher.idle(),
        "expired request entered the execution queue"
    );
    let reply: CoordinatorReply = read_frame(&mut stream).unwrap();
    let CoordinatorReply::Failure(error) = reply else {
        panic!("expired request unexpectedly returned a graph result");
    };
    assert_eq!(error.code, "deadline_exceeded");
}

#[test]
fn deadline_calls_fail_promptly_when_owner_state_is_legacy() {
    let root = temp_dir("legacy-deadline");
    let mut state = test_state(
        TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap(),
    );
    state.supports_deadlines = false;
    let serialized = serde_json::to_value(&state).unwrap();
    let mut legacy = serialized.as_object().unwrap().clone();
    legacy.remove("supports_deadlines");
    let legacy_state: CoordinatorState = serde_json::from_value(legacy.into()).unwrap();
    assert!(!legacy_state.supports_deadlines);
    let client = test_client_with_state(&root, legacy_state);
    let error = client
        .execute_invocation_with_context(
            "health",
            &test_invocation(),
            ExecutionContext::with_timeout(Instant::now(), Duration::from_millis(500)),
        )
        .unwrap_err();
    assert_eq!(error.code, "coordinator_deadline_unsupported");
}

#[test]
fn four_parallel_reads_share_one_owner_and_ping() {
    let root = temp_dir("parallel-reads");
    let (tx, rx) = std::sync::mpsc::channel();
    let (_, _, gate) = execution_gate();
    let release = ReleaseGuard(gate.clone());
    let client = configured_client(
        &root,
        ExecutionDispatcher::configured(Default::default()),
        move |id, args, _| {
            tx.send(()).unwrap();
            wait_for_release(&gate);
            Ok(test_response(id, args))
        },
    );
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let c = client.clone();
            thread::spawn(move || c.execute_invocation("query", &test_invocation()))
        })
        .collect();
    for _ in 0..4 {
        rx.recv_timeout(Duration::from_secs(1)).unwrap();
    }
    client.ping().unwrap();
    release.release();
    for t in threads {
        t.join().unwrap().unwrap();
    }
    drop(client);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn extended_read_deadline_survives_hook_limit() {
    let root = temp_dir("extended-deadline");
    let client = test_client(&root, move |id, args, ctx| {
        assert!(ctx.remaining()?.unwrap() > Duration::from_secs(1));
        Ok(test_response(id, args))
    });
    let context = ExecutionContext::with_timeout(Instant::now(), Duration::from_secs(10));
    client
        .execute_invocation_with_context("query", &test_invocation(), context)
        .unwrap();
    drop(client);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn health_reports_owner_limits_and_completed_queries() {
    let root = temp_dir("health-execution");
    let client = configured_client(
        &root,
        ExecutionDispatcher::configured(Default::default()),
        |id, args, _| Ok(test_response(id, args)),
    );
    client
        .execute_invocation("query", &test_invocation())
        .unwrap();
    let reply = client
        .execute_invocation("health", &test_invocation())
        .unwrap();
    let report = &reply.payload["query_execution"];
    assert_eq!(report["limits"]["max_concurrent_reads"], 4);
    assert_eq!(report["completed"], 1);
    assert_eq!(report["queued"], 0);
    drop(client);
    fs::remove_dir_all(root).unwrap();
}
