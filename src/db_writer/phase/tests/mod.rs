use super::*;

#[test]
fn phase_query_keeps_successful_if_not_exists_idempotence_but_surfaces_native_error() {
    let root = std::env::temp_dir().join(format!(
        "phase-query-test-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("db.lbug");
    let database = open_ladybug_database_with_threads(&path, false, 1).unwrap();
    let connection = connect_ladybug_database(&database).unwrap();
    run_schema_query(
        &connection,
        "CREATE NODE TABLE IF NOT EXISTS `Thing`(`id` STRING PRIMARY KEY)",
    )
    .unwrap();
    run_schema_query(
        &connection,
        "CREATE NODE TABLE IF NOT EXISTS `Thing`(`id` STRING PRIMARY KEY)",
    )
    .unwrap();
    let error = run_schema_query(
        &connection,
        "CREATE NODE TABLE `Thing`(`id` STRING PRIMARY KEY)",
    )
    .unwrap_err();
    let message = error.to_string().to_lowercase();
    assert!(message.contains("already exists") || message.contains("exists already"));
    drop(connection);
    drop(database);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn phase_registry_scope_restores_nested_and_unwound_contexts() {
    assert!(PHASE_WORKSPACE_ROOT.with(|slot| slot.borrow().is_none()));
    with_phase_workspace_root(PathBuf::from("outer"), || {
        assert_eq!(
            PHASE_WORKSPACE_ROOT.with(|slot| slot.borrow().clone()),
            Some("outer".into())
        );
        let result = std::panic::catch_unwind(|| {
            with_phase_workspace_root(PathBuf::from("inner"), || {
                assert_eq!(
                    PHASE_WORKSPACE_ROOT.with(|slot| slot.borrow().clone()),
                    Some("inner".into())
                );
                panic!("test scope restoration");
            });
        });
        assert!(result.is_err());
        assert_eq!(
            PHASE_WORKSPACE_ROOT.with(|slot| slot.borrow().clone()),
            Some("outer".into())
        );
    });
    assert!(PHASE_WORKSPACE_ROOT.with(|slot| slot.borrow().is_none()));
}

#[test]
fn scoped_phase_request_lives_outside_candidate_and_preserves_database_path() {
    let root = std::env::temp_dir().join(format!(
        "phase-registry-test-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let registry = root.join("stable").join("phases");
    let request = LadybugWritePhaseRequest::new(
        root.join("run/candidate/db"),
        2,
        LadybugWritePhase::Index {
            table: "Function".into(),
        },
    );
    let path = write_phase_request(&request, Some(&registry)).unwrap();
    assert!(path.starts_with(&registry));
    assert!(!root.join("run").exists());
    let stored: LadybugWritePhaseRequest =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(stored.db_path, request.db_path);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(debug_assertions)]
#[test]
fn phase_test_allocation_is_scoped_to_the_ready_loader() {
    let root = std::env::temp_dir().join(format!(
        "phase-scoped-memory-test-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("ALLOCATE_BYTES-7"), "4096").unwrap();
    assert!(
        allocate_test_phase_memory(&root, 8).unwrap().is_none(),
        "a replacement loader must not inherit another loader's fault"
    );
    assert_eq!(
        allocate_test_phase_memory(&root, 7).unwrap().unwrap().len(),
        4096
    );
    fs::remove_dir_all(root).unwrap();
}

#[cfg(debug_assertions)]
#[test]
fn phase_test_allocation_requires_trigger_and_rejects_unbounded_memory() {
    let root = std::env::temp_dir().join(format!(
        "phase-memory-test-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    assert!(allocate_test_phase_memory(&root, 1).unwrap().is_none());
    fs::write(root.join("ALLOCATE_BYTES"), "536870913").unwrap();
    assert!(allocate_test_phase_memory(&root, 1)
        .unwrap_err()
        .contains("512 MiB"));
    fs::write(root.join("ALLOCATE_BYTES"), "4096").unwrap();
    let allocation = allocate_test_phase_memory(&root, 1).unwrap().unwrap();
    assert_eq!(allocation, vec![1_u8; 4096]);
    let ready: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("phase-1.memory.json")).unwrap()).unwrap();
    assert_eq!(ready["bytes"], 4096);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn phase_protocol_requires_v2_containment_contract() {
    assert!(validate_phase_protocol(2).is_ok());
    for version in [0, 1, 3] {
        let error = validate_phase_protocol(version).unwrap_err();
        assert!(error.contains(&format!("version {version}; expected 2")));
        assert!(error.contains("restart the daemon"));
    }
}

#[test]
fn error_tail_reads_at_most_the_limit_and_decodes_utf8_lossily() {
    let root = std::env::temp_dir().join(format!(
        "phase-error-tail-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("stderr");
    let mut contents = vec![b'x'; MAX_CHILD_ERROR_BYTES + 4096];
    contents[MAX_CHILD_ERROR_BYTES + 3] = 0xff;
    contents[MAX_CHILD_ERROR_BYTES + 4094] = 0xc3;
    contents[MAX_CHILD_ERROR_BYTES + 4095] = 0xa9;
    fs::write(&path, contents).unwrap();
    let tail = read_error_tail(&path).unwrap();
    assert!(tail.len() <= MAX_CHILD_ERROR_BYTES + "[stderr truncated]\n".len());
    assert!(tail.starts_with("[stderr truncated]"));
    assert!(tail.contains('\u{fffd}'));
    assert!(tail.ends_with('é'));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn error_tail_reader_requests_no_more_than_the_limit() {
    struct CountingCursor {
        cursor: std::io::Cursor<Vec<u8>>,
        requested: usize,
    }
    impl Read for CountingCursor {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            self.requested = self.requested.saturating_add(buffer.len());
            self.cursor.read(buffer)
        }
    }
    impl Seek for CountingCursor {
        fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
            self.cursor.seek(position)
        }
    }
    let mut reader = CountingCursor {
        cursor: std::io::Cursor::new(vec![b'x'; MAX_CHILD_ERROR_BYTES * 5]),
        requested: 0,
    };
    let tail = read_error_tail_from(&mut reader).unwrap();
    assert_eq!(reader.requested, MAX_CHILD_ERROR_BYTES);
    assert!(tail.starts_with("[stderr truncated]"));
    assert!(tail.len() <= MAX_CHILD_ERROR_BYTES + "[stderr truncated]\n".len());
}

#[test]
fn oversized_native_error_preserves_query_vs_explicit_checkpoint_boundary() {
    let statement = "COPY `Thing` FROM 'rows.json'";
    let request = LadybugWritePhaseRequest::new(
        "candidate/db",
        1,
        LadybugWritePhase::Copy {
            index: 0,
            total: 1,
            statement: statement.into(),
            runtime_loads: vec![],
        },
    );
    let native = "é".repeat(MAX_CHILD_ERROR_BYTES);
    let failures = [
        (
            copy_query_failure(0, 1, statement, &native),
            "operation=COPY-query",
        ),
        (
            checkpoint_failure("COPY statement 1/1", &native),
            "operation=explicit-CHECKPOINT",
        ),
    ];
    for (failure, boundary) in failures {
        let mut stderr =
            std::io::Cursor::new(format!("earlier native output\n{failure}\n").into_bytes());
        let tail = read_error_tail_from(&mut stderr).unwrap();
        let diagnostic = isolated_phase_error(&request, "exit status: 1", &tail);
        assert!(diagnostic.len() <= MAX_CHILD_ERROR_BYTES);
        assert!(diagnostic.contains("[stderr truncated]"));
        assert!(
            diagnostic.ends_with(boundary),
            "operation boundary was lost"
        );
        assert!(diagnostic.contains("copy=1/1 target=`Thing`"));
    }
}

#[test]
fn isolated_error_keeps_context_inside_the_cap() {
    let request = LadybugWritePhaseRequest::new(
        "candidate/db",
        2,
        LadybugWritePhase::Copy {
            index: 7,
            total: 10,
            statement: "COPY `DocumentationSource` FROM 'rows.csv'".into(),
            runtime_loads: vec![],
        },
    );
    let message = isolated_phase_error(&request, "exit status: 1", &"é".repeat(40_000));
    assert!(message.len() <= MAX_CHILD_ERROR_BYTES);
    assert!(message.contains("copy=8/10 target=`DocumentationSource`"));
    assert!(message.contains("max_num_threads=2"));
    assert!(std::str::from_utf8(message.as_bytes()).is_ok());
}

#[cfg(debug_assertions)]
#[test]
fn phase_trace_process_instance_is_stable_across_calls_and_threads() {
    let first = test_process_instance().unwrap();
    assert_eq!(first.len(), 64);
    assert!(first
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
    assert_eq!(test_process_instance().unwrap(), first);
    assert_eq!(
        std::thread::spawn(|| test_process_instance().unwrap())
            .join()
            .unwrap(),
        first
    );
}

#[cfg(debug_assertions)]
#[test]
fn copy_trace_metadata_reports_generated_file_bytes() {
    let root = std::env::temp_dir().join(format!(
        "phase-copy-source-{}-{}",
        std::process::id(),
        PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("rows with spaces.json");
    fs::write(&source, b"[{}]").unwrap();
    let statement = format!(
        "COPY `Thing` FROM \"{}\"",
        crate::staging_writer::copy_path(&source)
    );
    let (observed_path, observed_bytes) = copy_source_metadata(&statement).unwrap();
    assert_eq!(
        fs::canonicalize(observed_path).unwrap(),
        fs::canonicalize(&source).unwrap()
    );
    assert_eq!(observed_bytes, 4);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn phase_request_v2_preserves_thread_setting() {
    let request = LadybugWritePhaseRequest::new(
        "candidate/db",
        3,
        LadybugWritePhase::Copy {
            index: 2,
            total: 4,
            statement: "COPY `Function` FROM 'functions.csv'".into(),
            runtime_loads: vec!["LOAD extension".into()],
        },
    );
    let roundtrip: LadybugWritePhaseRequest =
        serde_json::from_slice(&serde_json::to_vec(&request).unwrap()).unwrap();
    assert_eq!(roundtrip.version, 2);
    assert_eq!(roundtrip.max_num_threads, 3);
    assert!(matches!(
        roundtrip.phase,
        LadybugWritePhase::Copy {
            index: 2,
            total: 4,
            ..
        }
    ));
}

#[test]
fn utf8_truncation_does_not_split_codepoints() {
    assert_eq!(utf8::truncate_utf8_head("a水", 2), "a");
    assert_eq!(utf8::truncate_utf8_tail("水a", 2), "a");
}

#[cfg(debug_assertions)]
#[test]
fn copy_source_decodes_tab_escape() {
    assert_eq!(escape::unescape('t'), '\t');
}

#[cfg(debug_assertions)]
#[test]
fn allocation_rejects_oversized_values() {
    assert!(allocation::size("536870913").is_err());
}

#[test]
fn phase_protocol_rejects_next_version() {
    assert!(protocol::validate_phase_protocol(PHASE_PROTOCOL_VERSION + 1).is_err());
}

#[test]
fn plain_request_creation_refuses_existing_files() {
    let dir = std::env::temp_dir().join(format!(
        "cbg-writer-output-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.as_path().join("request");
    fs::write(&path, b"original").unwrap();
    let request = LadybugWritePhaseRequest::new(
        "db",
        1,
        LadybugWritePhase::Index {
            table: "File".into(),
        },
    );
    assert!(!output::create(&path, &request, false).unwrap());
    assert_eq!(fs::read(path).unwrap(), b"original");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_request_path_includes_sequence() {
    let location = request::local(Path::new("root"), 42);
    assert!(location
        .path
        .ends_with(format!(".ladybug-phase-{}-42.json", std::process::id())));
    assert!(location.owner.is_none());
}

#[test]
fn bound_workspace_survives_cleanup() {
    let dir = std::env::temp_dir().join(format!(
        "cbg-writer-guard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let workspace = dir.as_path();
    let marker = workspace.join(".workspace.binding");
    fs::write(&marker, b"bound").unwrap();
    Paths {
        workspace,
        request: &workspace.join("request"),
        stderr: &workspace.join("stderr"),
    }
    .cleanup();
    assert!(marker.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn registry_workspace_uses_request_parent() {
    assert_eq!(
        launch::workspace_path(Path::new("root/request.json"), true),
        Path::new("root")
    );
}
