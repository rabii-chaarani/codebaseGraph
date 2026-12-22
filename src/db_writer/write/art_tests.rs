use super::*;
use crate::protocol::NativeSyntaxMaterializationRequest;
use crate::staging_writer::write_graph_rows;
use lbug::Value;

fn fixture(label: &str) -> (NativeSyntaxMaterializationRequest, Vec<String>) {
    let root = crate::test_paths::unique_temp_dir(&format!("graph-index-{label}"));
    fs::create_dir(&root).unwrap();
    let input = NativeSyntaxMaterializationRequest {
        db_path: root.join("db.lbug").to_string_lossy().into(),
        ..Default::default()
    };
    let mut copies = Vec::new();
    for (table, id) in [("File", "a"), ("Function", "b"), ("File", "c")] {
        let path = root.join(format!("{id}.json"));
        fs::write(&path, format!(r#"[{{"id":"{id}"}}]"#)).unwrap();
        copies.push(format!(
            r#"COPY `{table}` FROM "{}";"#,
            crate::staging_writer::copy_path(&path)
        ));
    }
    (input, copies)
}

fn check_indexes(input: &NativeSyntaxMaterializationRequest, single: &str) {
    let path = Path::new(&input.db_path);
    {
        let db = open_ladybug_database_with_threads(path, true, 1).unwrap();
        let connection = connect_ladybug_database(&db).unwrap();
        let indexes: Vec<_> = connection
            .query("CALL SHOW_INDEXES() RETURN *")
            .unwrap()
            .collect();
        for (table, kind) in [("File", "HASH"), ("Function", single)] {
            let row = indexes
                .iter()
                .find(|row| row[0] == Value::String(table.into()))
                .unwrap();
            assert_eq!(row[1], Value::String(format!("pk_{table}_id")));
            assert_eq!(row[2], Value::String(kind.into()));
        }
        let mut rows = connection
            .query("MATCH (n:Function {id: 'b'}) RETURN n.id")
            .unwrap();
        assert_eq!(rows.next().unwrap(), vec![Value::String("b".into())]);
        assert!(rows.next().is_none());
    }
    if single == "ART" {
        crate::storage::maintenance::inspection::native_projection::index_tests::check_mixed_indexes(path);
    }
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn generated_single_copy_uses_art_and_repeated_target_keeps_hash() {
    let (input, copies) = fixture("generated");
    write_graph_rows(&input, &copies, false).unwrap();
    check_indexes(&input, "ART");
}

#[test]
fn caller_supplied_schema_keeps_hash() {
    let (mut input, copies) = fixture("caller");
    input.schema_statements =
        crate::api::catalog::schema_statements_from_copy_statements(false, &copies);
    write_graph_rows(&input, &copies, false).unwrap();
    check_indexes(&input, "HASH");
}

#[test]
fn duplicate_ids_fail_before_publication() {
    let (input, copies) = fixture("duplicate");
    let dir = Path::new(&input.db_path).parent().unwrap();
    fs::write(dir.join("b.json"), r#"[{"id":"b"},{"id":"b"}]"#).unwrap();
    let error = write_graph_rows(&input, &copies, false)
        .unwrap_err()
        .to_string();
    assert!(error.contains("duplicated primary key"), "{error}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn public_low_level_request_keeps_hash() {
    let (input, copies) = fixture("public");
    write_database(LadybugWriteRequest {
        db_path: input.db_path.clone(),
        max_num_threads: 1,
        defer_hash_indexes: true,
        include_fts: false,
        schema_statements: crate::api::catalog::schema_statements_from_copy_statements(
            false, &copies,
        ),
        copy_statements: copies,
    })
    .unwrap();
    check_indexes(&input, "HASH");
}
