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
