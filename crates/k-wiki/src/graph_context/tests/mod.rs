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
    let adapter = GraphContextAdapter::new(FakeClient(Ok(json!({
        "results": [{
            "id": "n1",
            "type": "Function",
            "label": "handler",
            "path": "/secret/repo/src.rs",
            "summary": "x".repeat(300),
            "raw": "not exposed"
        }]
    }))));
    let result = adapter.search(Path::new("."), "handler");

    assert_eq!(result.status, GraphContextStatus::Available);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].path, None);
    assert!(result.items[0].summary.as_ref().unwrap().ends_with('…'));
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
fn results_take_priority_even_when_malformed() {
    let payload = json!({"results":null,"context":[{"id":"a","label":"A"}]});
    assert!(translation::context(&payload, 1).is_empty());
    let fallback = json!({"context":[{"id":"a","label":"A"}]});
    assert_eq!(translation::context(&fallback, 1).len(), 1);
}
