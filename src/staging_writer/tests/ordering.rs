use super::*;

#[test]
fn deterministic_output_sorts_rows_connectors_and_copy_statements() {
    let staging_dir = temp_staging_dir("deterministic_output");
    let partition = partition(
        "hash-1",
        vec![
            node("sym:b", "Symbol", "b"),
            node("file:z", "File", "z.py"),
            node("ref:z", "Reference", "a"),
            node("sym:a", "Symbol", "a"),
            node("file:a", "File", "a.py"),
        ],
        vec![
            edge("edge:b", "Contains", "file:z", "sym:b"),
            edge("edge:a", "Contains", "file:a", "sym:a"),
            edge("edge:r", "References", "ref:z", "sym:a"),
        ],
    );

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&partition);
    let result = staging.finish().unwrap();

    let statement_tables = result
        .copy_statements
        .iter()
        .map(|statement| statement.split(" FROM ").next().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        statement_tables,
        vec![
            "COPY `File`",
            "COPY `Reference`",
            "COPY `Symbol`",
            "COPY `Contains`",
            "COPY `References`",
            "COPY `FROM_Contains`",
            "COPY `TO_Contains`",
            "COPY `FROM_References`",
            "COPY `TO_References`",
        ]
    );

    let symbol_rows = read_json_array(&staging_dir.join("symbol.json"));
    assert_eq!(symbol_rows[0]["id"], "sym:a");
    assert_eq!(symbol_rows[1]["id"], "sym:b");
    let edge_rows = read_json_array(&staging_dir.join("contains.json"));
    assert_eq!(edge_rows[0]["id"], "edge:a");
    assert_eq!(edge_rows[1]["id"], "edge:b");
    let reference_rows = read_json_array(&staging_dir.join("references.json"));
    assert_eq!(reference_rows[0]["id"], "edge:r");

    let from_csv =
        fs::read_to_string(staging_dir.join("from_contains__file__contains.csv")).unwrap();
    assert_eq!(
        from_csv.lines().collect::<Vec<_>>(),
        vec![
            "from_id,to_id,role",
            "file:a,edge:a,source",
            "file:z,edge:b,source",
        ]
    );
    let to_csv = fs::read_to_string(staging_dir.join("to_contains__contains__symbol.csv")).unwrap();
    assert_eq!(
        to_csv.lines().collect::<Vec<_>>(),
        vec![
            "from_id,to_id,role",
            "edge:a,sym:a,target",
            "edge:b,sym:b,target",
        ]
    );
    assert!(staging_dir
        .join("from_references__reference__references.csv")
        .exists());
    assert!(staging_dir
        .join("to_references__references__symbol.csv")
        .exists());
}

#[test]
fn small_budget_forces_spill_without_changing_deterministic_output() {
    let default_dir = temp_staging_dir("default_budget");
    let bounded_dir = temp_staging_dir("bounded_budget");
    let mut nodes = vec![node("file:one", "File", "file.py")];
    let mut edges = Vec::new();
    for index in (0..400).rev() {
        let symbol_id = format!("sym:{index:03}");
        nodes.push(node(&symbol_id, "Symbol", &format!("symbol_{index:03}")));
        edges.push(edge(
            &format!("edge:{index:03}"),
            "Contains",
            "file:one",
            &symbol_id,
        ));
    }
    let graph = partition("hash-spill", nodes, edges);

    let mut default = StagingAccumulator::new(&default_dir.to_string_lossy());
    default.add_partition(&graph);
    let default_result = default.finish().unwrap();

    let mut bounded =
        StagingAccumulator::with_chunk_limit(&bounded_dir.to_string_lossy(), 8_192).unwrap();
    bounded.add_partition(&graph);
    let bounded_result = bounded.finish().unwrap();

    assert_eq!(bounded_result.node_rows, 401);
    assert_eq!(bounded_result.edge_rows, 400);
    assert_eq!(bounded_result.unique_node_count, 401);
    assert_eq!(bounded_result.unique_edge_count, 400);
    assert_eq!(bounded_result.connector_rows, 800);
    assert!(bounded_result.spill_bytes > 0);
    assert!(bounded_result.high_water_bytes > 0);
    for entry in fs::read_dir(&bounded_dir).unwrap().filter_map(Result::ok) {
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            assert!(entry.metadata().unwrap().len() <= 8_192);
        }
    }
    assert_eq!(
        unique_statement_tables(&bounded_result.copy_statements),
        unique_statement_tables(&default_result.copy_statements)
    );
    assert_eq!(
        staged_json_rows(&bounded_dir),
        staged_json_rows(&default_dir)
    );
    assert_eq!(staged_csv_rows(&bounded_dir), staged_csv_rows(&default_dir));
    assert!(bounded_dir.join("symbol__000001.json").is_file());
    assert!(fs::read_dir(&bounded_dir)
        .unwrap()
        .filter_map(Result::ok)
        .any(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.ends_with("__000001.csv")
        }));
    for entry in fs::read_dir(&bounded_dir).unwrap().filter_map(Result::ok) {
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            assert!(entry.metadata().unwrap().len() <= 8_192);
        }
    }
    let database_path = bounded_dir.join("chunked-copy.lbdb");
    write_database(LadybugWriteRequest {
        db_path: database_path.to_string_lossy().into_owned(),
        max_num_threads: 1,
        defer_hash_indexes: false,
        include_fts: false,
        schema_statements: schema_statements_from_copy_statements(
            false,
            &bounded_result.copy_statements,
        ),
        copy_statements: bounded_result.copy_statements,
    })
    .unwrap();
}

#[test]
fn single_record_larger_than_chunk_target_roundtrips() {
    let staging_dir = temp_staging_dir("record_target");
    let graph = partition(
        "hash-1",
        vec![node("file:one", "File", &"label".repeat(128))],
        Vec::new(),
    );
    let mut staging =
        StagingAccumulator::with_chunk_limit(&staging_dir.to_string_lossy(), 64).unwrap();
    staging.add_partition(&graph);
    let result = staging.finish().unwrap();
    assert_eq!(result.node_rows, 1);
    let rows = read_json_array(&staging_dir.join("file.json"));
    assert_eq!(rows[0]["id"], "file:one");
    assert_eq!(rows[0]["label"], "label".repeat(128));
}
