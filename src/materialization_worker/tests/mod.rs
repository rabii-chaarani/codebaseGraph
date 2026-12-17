use super::*;

#[test]
fn empty_worker_cancellation_and_setup_failure_publish_terminal_owner() {
    {
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "cgraph-worker-terminal-{}-{}",
            std::process::id(),
            WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let storage = root.join("storage");
        let options = MaterializeOptions {
            storage_root: Some(storage.clone()),
            ..MaterializeOptions::default()
        };
        let polls = AtomicU64::new(0);
        let result = execute_isolated_worker(
            &options,
            None,
            |_| {},
            || polls.fetch_add(1, Ordering::SeqCst) >= 3,
            false,
            &root.join("never-spawned"),
        );
        let error = result.unwrap_err();
        assert_eq!(error, materialization_cancelled_error());
        let workspaces = fs::read_dir(storage.join("workers"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        assert_eq!(workspaces.len(), 1);
        assert!(
            workspaces[0].join(".workspace.binding").is_file(),
            "test must exercise an actual registered workspace"
        );
        let domain = ReferenceDomain::managed(&ManagedLayout::new(&storage)).unwrap();
        let memory =
            crate::storage::maintenance::collection::budget::CleanupMemory::new(8 * 1024 * 1024)
                .unwrap();
        crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
            &workspaces[0],
            &domain,
            &memory,
        )
        .unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn worker_request_ignores_retired_semantic_keys() {
    let request = MaterializationWorkerRequest {
        version: WORKER_PROTOCOL_VERSION,
        build_id: "build-1".to_string(),
        options: MaterializeOptions::default(),
        candidate_paths: Some(vec!["src/lib.rs".to_string()]),
    };
    let mut encoded = serde_json::to_value(&request).unwrap();
    let options = encoded["options"].as_object_mut().unwrap();
    options.insert("semantic_enrichment".to_string(), serde_json::json!(true));
    options.insert(
        "semantic_provider_mode".to_string(),
        serde_json::json!("remote"),
    );
    let decoded: MaterializationWorkerRequest = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded.version, WORKER_PROTOCOL_VERSION);
    assert_eq!(decoded.build_id, "build-1");
    assert_eq!(
        decoded.candidate_paths,
        Some(vec!["src/lib.rs".to_string()])
    );
    let encoded = serde_json::to_value(decoded).unwrap();
    assert!(encoded["options"].get("semantic_enrichment").is_none());
    assert!(encoded["options"].get("semantic_provider_mode").is_none());
}

#[test]
fn explicit_worker_request_has_no_refresh_candidate_override() {
    let request = MaterializationWorkerRequest {
        version: WORKER_PROTOCOL_VERSION,
        build_id: "build-explicit".to_string(),
        options: MaterializeOptions::default(),
        candidate_paths: None,
    };
    let encoded = serde_json::to_vec(&request).unwrap();
    let decoded: MaterializationWorkerRequest = serde_json::from_slice(&encoded).unwrap();
    assert!(decoded.candidate_paths.is_none());
    assert!(serde_json::to_value(&decoded)
        .unwrap()
        .get("supervisor_pid")
        .is_none());
}

#[test]
fn worker_lock_allows_only_one_active_owner() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-worker-lock-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let options = MaterializeOptions {
        db: Some(root.join("graph.ldb")),
        manifest: Some(root.join("manifest.json")),
        ..MaterializeOptions::default()
    };
    let first = acquire_worker_lease(&options).unwrap();
    assert!(acquire_worker_lease(&options).is_err());
    drop(first);
    assert!(acquire_worker_lease(&options).is_ok());
}

#[test]
fn cancellable_worker_lock_wait_stops_when_cancelled() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-worker-lock-cancel-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let options = MaterializeOptions {
        db: Some(root.join("graph.ldb")),
        manifest: Some(root.join("manifest.json")),
        ..MaterializeOptions::default()
    };
    let held = acquire_worker_lease(&options).unwrap();
    let polls = AtomicU64::new(0);
    let should_cancel = || polls.fetch_add(1, Ordering::SeqCst) >= 1;
    let started = std::time::Instant::now();
    let result = acquire_worker_lease_cancellable(&options, &should_cancel);
    assert!(matches!(
        result,
        Err(error) if error == materialization_cancelled_error()
    ));
    assert!(started.elapsed() < Duration::from_secs(1));
    drop(held);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn progress_drain_discards_oversized_frames_and_continues_bounded() {
    let valid = serde_json::to_vec(&WorkerProgressFrame {
        version: WORKER_PROTOCOL_VERSION,
        build_id: "build-progress".to_string(),
        phase: "complete".to_string(),
        current: 1,
        total: 1,
        path: None,
    })
    .unwrap();
    let mut input = vec![b'x'; MAX_PROGRESS_FRAME_BYTES + 1];
    input.push(b'\n');
    input.extend(valid);
    input.push(b'\n');
    assert_eq!(
        drain_progress(std::io::Cursor::new(input), "build-progress"),
        ProgressDrainStats {
            valid_frames: 1,
            oversized_frames: 1,
        }
    );
}

#[test]
fn legacy_pid_state_is_retired_without_waiting_for_process() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-legacy-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let options = MaterializeOptions {
        storage_root: Some(root.clone()),
        ..MaterializeOptions::default()
    };
    let state_path = worker_state_path(&options).unwrap();
    fs::create_dir_all(state_path.parent().unwrap()).unwrap();
    write_json_atomically(
        &state_path,
        &WorkerState {
            version: 1,
            build_id: "legacy".into(),
            worker_pid: std::process::id(),
        },
    )
    .unwrap();
    recover_orphan_worker(&options, &|| false).unwrap();
    assert!(!state_path.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unrelated_workspace_without_global_state_is_preserved_without_blocking_current_request() {
    use fs2::FileExt;
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-held-lifecycle-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let options = MaterializeOptions {
        storage_root: Some(root.clone()),
        ..MaterializeOptions::default()
    };
    let workspace = worker_workspace_root(&options)
        .unwrap()
        .join("worker-pre-ready");
    let lifecycle = workspace.join(".lifecycle-pre-ready");
    fs::create_dir_all(&lifecycle).unwrap();
    let lease = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    lease.lock_exclusive().unwrap();
    recover_orphan_worker(&options, &|| false).unwrap();
    assert!(workspace.exists());
    assert!(fs2::FileExt::try_lock_exclusive(
        &OpenOptions::new()
            .read(true)
            .write(true)
            .open(lifecycle.join("lease"))
            .unwrap()
    )
    .is_err());
    drop(lease);
    recover_orphan_worker(&options, &|| false).unwrap();
    assert!(
        workspace.exists(),
        "unrelated orphan collection is exclusively a bounded-controller duty"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn v2_retirement_matches_descriptor_build_identity() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-descriptor-state-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("worker.json");
    let descriptor = BuildDescriptorV2 {
        version: 2,
        build_id: "guardian-identity".into(),
        lifecycle_dir: root.join(".lifecycle-test"),
        endpoint: "127.0.0.1:1".into(),
        nonce: "test-only".into(),
        worker_pid: 123,
        guardian_pid: 124,
        proof: process_lifecycle::ContainmentProof::Pending,
    };
    write_json_atomically(&state_path, &descriptor).unwrap();
    remove_worker_state(&state_path, "caller-result-identity");
    assert!(state_path.exists());
    remove_worker_state(&state_path, &descriptor.build_id);
    assert!(!state_path.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn malformed_v2_state_is_preserved_as_unknown() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-unknown-{}-{}",
        std::process::id(),
        WORKER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let options = MaterializeOptions {
        storage_root: Some(root.clone()),
        ..MaterializeOptions::default()
    };
    let state_path = worker_state_path(&options).unwrap();
    fs::create_dir_all(state_path.parent().unwrap()).unwrap();
    write_json_atomically(
        &state_path,
        &WorkerState {
            version: 2,
            build_id: "unknown".into(),
            worker_pid: std::process::id(),
        },
    )
    .unwrap();
    let error = recover_orphan_worker(&options, &|| false).unwrap_err();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&error).unwrap()["error"],
        "containment_unknown"
    );
    assert!(state_path.exists());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn progress_accepts_the_exact_bound_then_discards_overflow() {
    let mut bytes = vec![0; MAX_PROGRESS_FRAME_BYTES - 1];
    assert!(frame::append(&mut bytes, b"a"));
    assert_eq!(bytes.len(), MAX_PROGRESS_FRAME_BYTES);
    assert!(!frame::append(&mut bytes, b"b"));
    assert!(bytes.is_empty());
}
#[test]
fn unsupported_worker_protocol_is_rejected_before_execution() {
    let path = std::env::temp_dir().join(format!(
        "worker-invalid-{}-{}.json",
        std::process::id(),
        managed_generation_id()
    ));
    let payload = MaterializationWorkerRequest {
        version: 0,
        build_id: "invalid".into(),
        options: MaterializeOptions::default(),
        candidate_paths: None,
    };
    write_worker_request(&path, &payload).unwrap();
    let error = request::read(&path).unwrap_err();
    fs::remove_file(path).unwrap();
    assert!(error.contains("unsupported materialization worker protocol"));
}
#[test]
fn unsupported_worker_state_remains_untrusted() {
    let error = retire::state(Path::new("unused"), serde_json::json!({"version":99})).unwrap_err();
    assert!(error.contains("containment_unknown"));
    assert!(error.contains("unsupported or missing worker state version"));
}
#[test]
fn reject_result_for_another_worker_build() {
    let path = std::env::temp_dir().join(format!("wrong-build-{}", managed_generation_id()));
    let result = MaterializationWorkerResult {
        version: WORKER_PROTOCOL_VERSION,
        build_id: "other".into(),
        outcome: Err("unrelated".into()),
    };
    process_lifecycle::write_private_json_new(&path, &result).unwrap();
    let error = records::read_worker_result(&path, "expected").unwrap_err();
    fs::remove_file(path).unwrap();
    assert!(error.contains("result identity is invalid"));
}
#[test]
fn absent_publication_marker_has_no_digest() {
    let path = std::env::temp_dir().join(format!("missing-marker-{}", managed_generation_id()));
    assert_eq!(marker::hash(&path, "marker").unwrap(), None);
}
#[test]
fn worker_launch_paths_belong_to_the_allocated_workspace() {
    let root = Path::new("worker-test");
    let exe = Path::new("cbg");
    let spec = spawn::specification(root, exe);
    assert_eq!(spec.workspace, root);
    assert_eq!(spec.stderr_path, root.join("stderr.log"));
    assert_eq!(spec.args[2], root.join("request.json").into_os_string());
    assert_eq!(spec.args[3], root.join("result.json").into_os_string());
    assert_eq!(spec.guardian_executable.as_deref(), Some(exe));
}
#[test]
fn clearing_execution_reports_no_pid_and_keeps_foreign_state() {
    let root = std::env::temp_dir().join(format!("cbg-{}", managed_generation_id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("state.json");
    let state = WorkerState {
        version: 1,
        build_id: "other".to_string(),
        worker_pid: 123,
    };
    process_lifecycle::write_private_json_new(&path, &state).unwrap();
    let mut updates = Vec::new();
    teardown::clear_worker_execution_state(&path, "active", &root, &mut |pid| updates.push(pid));
    assert_eq!(updates, [None]);
    assert!(path.exists());
    fs::remove_dir_all(root).unwrap();
}
