use super::{execute_graph_search, GraphSearchRequest};
use crate::api::catalog::schema_statements_from_copy_statements;
use crate::db_writer::{write_database, LadybugWriteRequest};
use std::fs;

#[test]
fn manifest_without_backend_metadata_uses_legacy_ladybug_fts() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-legacy-search-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let db_path = root.join("graph.ldb");
    let manifest_path = root.join("manifest.json");
    let rows_path = root.join("function.json");
    fs::write(
        &rows_path,
        serde_json::to_vec(&[serde_json::json!({
            "id": "fn:legacy",
            "label": "LegacySearchTarget",
            "kind": "function",
            "language": "rust",
            "path": "src/legacy.rs",
            "qualified_name": "LegacySearchTarget",
            "summary": "legacy search fixture",
            "text": "legacy search fixture",
            "metadata": {}
        })])
        .unwrap(),
    )
    .unwrap();
    let copy_statements = vec![format!(
        "COPY `Function` FROM \"{}\";",
        rows_path.to_string_lossy().replace('\\', "/")
    )];
    write_database(LadybugWriteRequest {
        db_path: db_path.to_string_lossy().to_string(),
        max_num_threads: 1,
        defer_hash_indexes: false,
        include_fts: true,
        schema_statements: schema_statements_from_copy_statements(true, &copy_statements),
        copy_statements,
    })
    .unwrap();
    fs::write(
        &manifest_path,
        r#"{"schema_version":4,"ontology":"test","parser_version":"test","files":{}}"#,
    )
    .unwrap();

    let results = execute_graph_search(
        &db_path,
        &manifest_path,
        &GraphSearchRequest {
            query: "LegacySearchTarget".to_string(),
            layer: "semantic".to_string(),
            limit: 3,
            profile: "brief".to_string(),
            budget: 0,
            context_limit: 0,
            max_depth: None,
            detail: "slim".to_string(),
        },
    )
    .unwrap();
    assert!(results.iter().any(|result| result["id"] == "fn:legacy"));
    fs::remove_dir_all(root).unwrap();
}

mod checks {
    use super::super::*;

    #[test]
    fn syntax_capture_has_lower_priority_than_symbol() {
        assert_eq!(priority::entity_priority_score("SyntaxCapture"), 0.1);
        assert_eq!(priority::entity_priority_score("Symbol"), 0.25);
    }

    #[test]
    fn backend_rows_keep_rank_and_column_order() {
        let hit = SearchHitRow::from_row(
            &[Value::String("abc".into()), Value::String("label".into())],
            "File".into(),
            1.25,
            3,
            "semantic".into(),
        );
        assert_eq!(
            (
                hit.id.as_str(),
                hit.label.as_str(),
                hit.score,
                hit.index_order
            ),
            ("abc", "label", 1.25, 3)
        );
        assert_eq!(hit.line_start, None);
    }

    #[test]
    fn fts_skips_non_string_node_types() {
        let index = json!({"node_types":["File",null,"Function"]});
        assert_eq!(
            layers::node_types(&index).collect::<Vec<_>>(),
            ["File", "Function"]
        );
    }

    #[test]
    fn graph_json_preserves_large_int_as_text() {
        assert_eq!(
            json_value::json_safe_value(Value::Int128(i128::MAX)),
            json!(i128::MAX.to_string())
        );
        assert_eq!(count_value::value_to_u64(&Value::Int8(-1)), None);
    }

    #[test]
    fn graph_rows_report_truncation_on_extra_row_only() {
        for n in [1, 2] {
            let rows = (0..n).map(|_| vec![Value::Int64(3)]);
            assert_eq!(results::collect(rows, 1), (vec![vec![json!(3)]], n > 1));
        }
    }

    #[test]
    fn neighbor_direction_reverses_allowed_types() {
        let schema =
            json!({"relation_types":[{"name":"R","source_types":["A"],"target_types":["B"]}]});
        assert_eq!(targets::types(&schema, "R", "incoming", "B"), ["A"]);
        assert!(targets::types(&schema, "R", "outgoing", "B").is_empty());
    }

    #[test]
    fn context_deduplicates_per_direction_with_depth_bound() {
        let mut walk = Traversal::default();
        for d in ["incoming", "incoming", "outgoing"] {
            walk.accept(json!({"id":"A","type":"File"}), d, "R", 1, 1);
        }
        assert_eq!(walk.context.len(), 2);
        assert!(walk.frontier.is_empty());
    }
}
mod concurrency;
