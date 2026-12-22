use super::*;
use std::cell::RefCell;
use std::path::PathBuf;

fn request(copy_count: usize) -> (PathBuf, LadybugWriteRequest) {
    let root = std::env::temp_dir().join(format!(
        "writer-phase-order-{}-{}-{}",
        std::process::id(),
        copy_count,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut statements = (0..copy_count)
        .map(|i| format!("COPY `Thing` FROM 'rows{i}.csv'"))
        .collect::<Vec<_>>();
    statements.push("COPY `FROM_Links` FROM 'links.csv'".into());
    let request = LadybugWriteRequest {
        db_path: root.join("candidate.lbug").to_string_lossy().to_string(),
        max_num_threads: 3,
        defer_hash_indexes: true,
        include_fts: true,
        schema_statements: vec![
            "CREATE NODE TABLE IF NOT EXISTS `Thing`(`id` STRING PRIMARY KEY)".into(),
            "CALL CREATE_FTS_INDEX('Thing', 'thing', ['id'])".into(),
        ],
        copy_statements: statements,
    };
    (root, request)
}

#[test]
fn isolated_phase_schedule_stops_after_first_error_without_replay() {
    let successful_schedule = ["schema", "copy0", "index", "copy1", "copy2", "postcopy"];
    for failure_index in 0..successful_schedule.len() {
        let (root, request) = request(2);
        fs::create_dir_all(&root).unwrap();
        let calls = RefCell::new(Vec::new());
        let result = write_database_isolated_with(&request, |request, phase| {
            let ordinal = calls.borrow().len();
            let phase_request = phase_request(request, phase.clone());
            let encoded = serde_json::to_value(&phase_request).unwrap();
            assert!(encoded.get("buffer_pool_bytes").is_none());
            assert!(encoded.get("worker_memory_bytes").is_none());
            calls.borrow_mut().push(phase);
            if ordinal == failure_index {
                Err(NativeError::Database(
                    "first failure: buffer pool is full".into(),
                ))
            } else {
                Ok(1)
            }
        });
        assert_eq!(
            result.unwrap_err().to_string(),
            "first failure: buffer pool is full"
        );
        let phases = calls.into_inner();
        assert_eq!(phases.len(), failure_index + 1);
        for (ordinal, phase) in phases.iter().enumerate() {
            match (successful_schedule[ordinal], phase) {
                ("schema", LadybugWritePhase::Schema { .. }) => {}
                ("copy0", LadybugWritePhase::Copy { index: 0, .. }) => {}
                ("copy1", LadybugWritePhase::Copy { index: 1, .. }) => {}
                ("copy2", LadybugWritePhase::Copy { index: 2, .. }) => {}
                ("index", LadybugWritePhase::Index { .. }) => {}
                ("postcopy", LadybugWritePhase::PostCopy { .. }) => {}
                other => panic!("unexpected phase schedule row: {other:?}"),
            }
        }
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn query_errors_are_not_suppressed_by_duplicate_ddl_wording() {
    let root = std::env::temp_dir().join(format!("writer-query-test-{}", std::process::id()));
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
fn node_targets_exclude_connector_tables() {
    assert_eq!(targets::node_table_name("COPY `TO_File` FROM x"), None);
}

#[test]
fn indexes_emit_early_table_once() {
    let mut indexes = Indexes::default();
    indexes.early.insert("File".into());
    let copy = "COPY `File` FROM x";
    assert_eq!(indexes.record(copy).unwrap(), Some("File"));
    assert_eq!(indexes.record(copy).unwrap(), None);
}

#[test]
fn single_chunk_indexes_are_sorted_before_connectors() {
    let (_, mut input) = request(0);
    input.copy_statements = ["Z", "A", "TO_R"]
        .map(|table| format!("COPY `{table}` FROM 'data'"))
        .into();
    let mut order = Vec::new();
    schedule::visit(&input, |step| {
        order.push(match step {
            Step::Node(i, _) => format!("N{i}"),
            Step::Connector(i, _) => format!("C{i}"),
            Step::Index(name) => name.into(),
        });
        Ok(())
    })
    .unwrap();
    assert_eq!(order, ["N0", "N1", "A", "Z", "C2"]);
}
#[path = "relations.rs"]
mod relations_tests;
