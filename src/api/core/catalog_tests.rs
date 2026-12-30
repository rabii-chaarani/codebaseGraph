use super::*;
use crate::api::{OutputFormat, RepoSelector};
use serde_json::json;

fn call(operation: &str, arguments: serde_json::Value) -> Result<OperationResponse, ApiError> {
    ApiCore::new().execute_invocation(
        operation,
        &OperationInvocation {
            repo: RepoSelector::default(),
            arguments,
            output_format: OutputFormat::Typed,
        },
    )
}

#[test]
fn catalog_does_not_receive_maintenance_projection_or_require_a_repository() {
    let payload = call("schema", json!({})).unwrap().payload;
    assert!(payload.get("maintenance").is_none());
    assert!(payload.get("ontology").is_none());
    assert_eq!(payload["node_id"], json!(["path", "tree_key", "ordinal"]));
}

#[test]
fn rejects_retired_arguments_without_accessing_a_repository() {
    for (operation, arguments) in [
        (
            "query",
            json!({"statement":"CREATE NODE TABLE T(id INT64 PRIMARY KEY)"}),
        ),
        (
            "query",
            json!({"language":"rust","query":"(identifier)","parameters":{}}),
        ),
        ("context", json!({"node_id":"Function:1"})),
        (
            "context",
            json!({"node_id":"SyntaxCapture:1","node_type":"SyntaxCapture","layer":"semantic"}),
        ),
        ("context", json!({"path":"a.rs","byte":0,"profile":"brief"})),
        ("syntax", json!({})),
        ("search", json!({"query":"x","layer":"semantic"})),
        ("search", json!({"query":"x","layer":"hybrid"})),
        ("search", json!({"query":"x","layer":"raw"})),
        ("search", json!({"query":"x","detail":"standard"})),
    ] {
        assert_eq!(
            call(operation, arguments).unwrap_err().code,
            "invalid_syntax_request"
        );
    }
}
#[test]
fn health_rejects_legacy_confirmation() {
    for value in [
        json!(true),
        json!(false),
        json!(null),
        json!("true"),
        json!(1),
        json!([]),
        json!({}),
    ] {
        assert_eq!(
            call("health", json!({"confirm_legacy_quiescence":value}))
                .unwrap_err()
                .code,
            "invalid_syntax_request"
        );
    }
}

#[test]
fn syntax_health_preserves_maintenance_failure_before_block_rendering() {
    use crate::storage::maintenance::collection::scheduler::DriverError;
    let root = crate::test_paths::unique_temp_dir("syntax-health-unavailable");
    std::fs::create_dir_all(&root).unwrap();
    let core =
        ApiCore::for_coordinator_with_maintenance(None, None, Some(DriverError::ResourceLimit));
    let response = unavailable_health(&core, root.clone());
    check_health_failure(&response.payload);
    assert!(!root.join(".codebaseGraph").exists());
    std::fs::remove_dir(root).unwrap();
}
fn unavailable_health(core: &ApiCore, root: std::path::PathBuf) -> OperationResponse {
    core.execute_invocation(
        "health",
        &OperationInvocation {
            repo: RepoSelector {
                repo_root: Some(root),
                ..Default::default()
            },
            arguments: json!({}),
            output_format: OutputFormat::Block,
        },
    )
    .unwrap()
}
fn check_health_failure(payload: &serde_json::Value) {
    let status = &payload["structured"];
    assert_eq!(status["graph_readable"], false);
    assert_eq!(
        status["maintenance"]["reasons"][0],
        "maintenance_initialization_failed"
    );
    assert!(payload["text"]
        .as_str()
        .unwrap()
        .contains("maintenance_initialization_failed"));
}
