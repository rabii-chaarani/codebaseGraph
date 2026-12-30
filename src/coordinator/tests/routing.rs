use super::*;

#[test]
fn managed_coordinator_acquisition_preserves_real_fresh_root_enrollment() {
    use crate::storage::maintenance::lifecycle::ownership::{
        observe_reference_epoch, EpochObservation, ReferenceDomain,
    };
    let root = fs::canonicalize(temp_dir("managed-first-acquisition")).unwrap();
    let state = root.join(".codebaseGraph");
    fs::create_dir(&state).unwrap();
    let storage = root.join("fresh-managed-storage");
    let config_path = state.join("config.json");
    fs::write(
        &config_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2, "repo_root": root, "storage_root": storage
        }))
        .unwrap(),
    )
    .unwrap();
    let selector = RepoSelector {
        repo_root: Some(root.clone()),
        config_path: Some(config_path),
        ..Default::default()
    };
    let paths = coordinator_control_paths(&selector).unwrap();
    assert!(
        !storage.exists(),
        "path-only observation created the producer namespace"
    );
    let layout = paths
        .managed_initialization
        .as_ref()
        .expect("managed storage");
    assert_eq!(layout.storage_root(), storage);
    let client =
        CoordinatorClient::connect_or_start(CoordinatorApiConfig::new(selector, None)).unwrap();
    assert!(paths.lock.exists());
    let domain = ReferenceDomain::managed(layout).unwrap();
    assert!(
        matches!(
            observe_reference_epoch(&domain).unwrap(),
            EpochObservation::Verified(_)
        ),
        "coordinator lock erased genuine first-root creation before factory enrollment"
    );
    client.drain_owned_operation();
    drop(client);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn request_receive_failure_is_retryable_before_dispatch() {
    use std::net::Shutdown;

    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut server, _) = listener.accept().unwrap();
    client.shutdown(Shutdown::Write).unwrap();

    let reply = receive_request(&mut server).unwrap_err();
    assert!(reply_is_safe_to_retry(&reply));
    assert!(!reply_requires_route_refresh(&reply));
    let CoordinatorReply::Failure(error) = reply else {
        panic!("closed request stream should produce a failure reply");
    };
    assert_eq!(error.code, COORDINATOR_REQUEST_RECEIVE_FAILED);
    assert!(error.retryable);
}

#[test]
fn retryable_receive_failure_retries_the_same_owner() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let token = "a".repeat(64);
    let server_token = token.clone();
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let request: CoordinatorRequest = read_frame(&mut stream).unwrap();
            assert_eq!(request.token, server_token);
            let reply = if attempt == 0 {
                coordinator_request_receive_failure("timed out before dispatch".to_string())
            } else {
                CoordinatorReply::Pong
            };
            write_frame(&mut stream, &reply).unwrap();
        }
    });

    let root = temp_dir("retry-receive");
    let client = CoordinatorClient {
        inner: Arc::new(ClientInner {
            control: CoordinatorControlPaths {
                lock: root.join("coordinator.lock"),
                state: root.join("coordinator.json"),
                managed_initialization: None,
                direct_initialization: None,
            },
            api_config: direct_config(&root),
            route: Mutex::new(CoordinatorRoute {
                state: Some(CoordinatorState {
                    version: COORDINATOR_PROTOCOL_VERSION,
                    endpoint,
                    token,
                    pid: std::process::id(),
                    supports_deadlines: true,
                    supports_read_budget: true,
                }),
                owner: None,
            }),
            monitor_stop: Arc::new(AtomicBool::new(false)),
            monitor: JoinedThread::new(None),
        }),
    };

    client.ping().unwrap();
    assert_eq!(client.endpoint(), Some(endpoint));
    server.join().unwrap();
}

#[test]
fn concurrent_clients_share_one_repository_coordinator() {
    let root = temp_dir("shared");
    let config = direct_config(&root);
    let mut clients = Vec::new();
    for _ in 0..20 {
        clients.push(CoordinatorClient::connect_or_start(config.clone()).unwrap());
    }

    let endpoint = clients[0].endpoint().unwrap();
    assert!(clients
        .iter()
        .all(|client| client.endpoint() == Some(endpoint)));
    assert_eq!(clients.iter().filter(|client| client.is_owner()).count(), 1);
    for client in &clients {
        client.ping().unwrap();
    }
    let refreshed_endpoint = clients[0].endpoint().unwrap();
    assert!(clients
        .iter()
        .all(|client| client.endpoint() == Some(refreshed_endpoint)));
    assert_eq!(clients.iter().filter(|client| client.is_owner()).count(), 1);
}

#[test]
fn follower_takes_over_after_owner_release() {
    let root = temp_dir("takeover");
    let config = direct_config(&root);
    let owner = CoordinatorClient::connect_or_start(config.clone()).unwrap();
    let follower = CoordinatorClient::connect_or_start(config).unwrap();
    let previous = owner.endpoint().unwrap();
    assert!(owner.is_owner());
    assert!(!follower.is_owner());

    drop(owner);
    let deadline = Instant::now() + ELECTION_TIMEOUT;
    while !follower.is_owner() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    assert!(
        follower.is_owner(),
        "standby did not take over within five seconds"
    );
    assert_ne!(follower.endpoint(), Some(previous));
}

#[test]
fn follower_refreshes_a_stale_authenticated_route() {
    let root = temp_dir("stale-route");
    let config = CoordinatorApiConfig::new(
        RepoSelector {
            repo_root: Some(root.clone()),
            ..Default::default()
        },
        None,
    );
    let owner = CoordinatorClient::connect_or_start(config.clone()).unwrap();
    let follower = CoordinatorClient::connect_or_start(config).unwrap();

    let invalidate_route = || {
        follower
            .inner
            .route
            .lock()
            .unwrap()
            .state
            .as_mut()
            .unwrap()
            .token = "0".repeat(64);
    };

    invalidate_route();
    let response = follower
        .execute_invocation(
            "syntax",
            &OperationInvocation {
                repo: RepoSelector::default(),
                arguments: serde_json::json!({"language": "python"}),
                output_format: crate::api::OutputFormat::Typed,
            },
        )
        .unwrap();
    assert_eq!(response.operation, "syntax");

    invalidate_route();
    follower.ping().unwrap();
    assert_eq!(follower.endpoint(), owner.endpoint());
    assert!(owner.is_owner());
    assert!(!follower.is_owner());
}

#[test]
fn ambiguous_operation_disconnect_is_not_replayed_or_retryable() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let received = Arc::new(AtomicU64::new(0));
    let server_received = Arc::clone(&received);
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let request: CoordinatorRequest = read_frame(&mut stream).unwrap();
        assert!(matches!(
            request.command,
            CoordinatorCommand::Execute { .. }
        ));
        server_received.fetch_add(1, Ordering::Relaxed);
        drop(stream);
    });
    let root = temp_dir("ambiguous-no-replay");
    let client = test_client_with_state(&root, test_state(endpoint));
    let error = client
        .execute_invocation("mutation", &test_invocation())
        .unwrap_err();
    assert_eq!(error.code, "coordinator_transport_error");
    assert!(!error.retryable);
    server.join().unwrap();
    assert_eq!(received.load(Ordering::Relaxed), 1);
}
