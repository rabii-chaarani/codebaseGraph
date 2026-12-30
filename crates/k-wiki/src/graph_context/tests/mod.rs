use super::paths::is_safe_relative_path;
use super::*;
use serde_json::json;

#[derive(Clone)]
struct FakeClient(Result<Value, String>);

impl GraphClient for FakeClient {
    fn search(&self, _root: &Path, _query: &str, _limit: usize) -> Result<Value, String> {
        self.0.clone()
    }

    fn context(
        &self,
        _root: &Path,
        _node_id: &str,
        _node_type: &str,
        _limit: usize,
    ) -> Result<Value, String> {
        self.0.clone()
    }
}

#[test]
fn public_results_are_bounded_and_path_safe() {
    let node = json!({
        "id": {"path":"src/lib.rs", "tree_key":"abc", "ordinal":2},
        "kind":"identifier",
        "preview":"λ".repeat(300),
        "summary":"not exposed",
        "raw":"not exposed"
    });
    let mut unsafe_node = node.clone();
    unsafe_node["id"]["path"] = json!("/secret/repo/src.rs");
    let adapter = GraphContextAdapter::new(FakeClient(Ok(json!({
        "nodes": [unsafe_node, node, node]
    }))))
    .with_result_limit(2);
    let result = adapter.search(Path::new("."), "handler");

    assert_eq!(result.status, GraphContextStatus::Available);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].path.as_deref(), Some("src/lib.rs"));
    assert_eq!(result.items[0].summary, None);
    assert_eq!(result.items[0].label, "λ".repeat(160));
    assert_eq!(
        adapter
            .context(Path::new("."), &result.items[0].id, "identifier")
            .items,
        result.items
    );
}

#[test]
fn path_safety_rejects_foreign_absolute_and_parent_paths() {
    for path in [
        "/secret/repo/src.rs",
        r"\secret\repo\src.rs",
        r"C:\secret\repo\src.rs",
        "C:/secret/repo/src.rs",
        "../secret/src.rs",
        r"..\secret\src.rs",
    ] {
        assert!(!is_safe_relative_path(path), "accepted unsafe path {path}");
    }
    for path in ["src/lib.rs", r"src\lib.rs"] {
        assert!(is_safe_relative_path(path), "rejected safe path {path}");
    }
}

#[test]
fn graph_failures_degrade_without_propagating_raw_errors() {
    let adapter = GraphContextAdapter::new(FakeClient(Err(
        "/private/repository/database failed".to_string()
    )));
    let result = adapter.search(Path::new("."), "handler");

    assert_eq!(result.status, GraphContextStatus::Degraded);
    assert!(result.items.is_empty());
}
#[test]
fn malformed_or_absent_nodes_never_fall_back_to_legacy_results() {
    let legacy = json!([{"id":"a","label":"A"}]);
    for payload in [
        json!({"nodes":null, "results":legacy,"context":legacy}),
        json!({"context":legacy}),
        json!({"results":legacy}),
    ] {
        let adapter = GraphContextAdapter::new(FakeClient(Ok(payload)));
        assert!(adapter
            .context(Path::new("."), "a", "Function")
            .items
            .is_empty());
        assert!(adapter.search(Path::new("."), "handler").items.is_empty());
    }
}
