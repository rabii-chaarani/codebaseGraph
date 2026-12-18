use super::health::refresh_health_payload;
use crate::api::contracts::{
    MaterializationRequest, McpInstallRequest, OperationInvocation, OperationRequest, OutputFormat,
    RepoSelector, RepositoryLifecycleRequest,
};
use crate::api::core::ApiCore;
use crate::api::{
    install_mcp_server, McpClientInstallOptions, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor,
};
use serde_json::json;
use std::{fs, path::PathBuf};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn write_legacy_install_config(root: &PathBuf) {
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_string_pretty(&json!({
            "schema_version": 1,
            "repo_root": root,
            "database_path": state.join("legacy.ldb"),
            "manifest_path": state.join("legacy-manifest.json"),
        }))
        .unwrap(),
    )
    .unwrap();
}

#[test]
fn operation_registry_is_unique_and_sorted() {
    let core = ApiCore::new();
    let operations = core.operations();
    let ids: Vec<_> = operations.iter().map(|entry| entry.id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    assert!(ids.iter().all(|id| core.resolve_operation(id).is_some()));
}

#[test]
fn resolve_unknown_operation_is_none() {
    let core = ApiCore::new();
    assert!(core.resolve_operation("_missing_").is_none());
}

#[test]
fn syntax_operation_publishes_the_selected_language_catalog() {
    let response = ApiCore::new()
        .execute_invocation(
            "syntax",
            &OperationInvocation {
                repo: RepoSelector::default(),
                arguments: json!({"language": "python"}),
                output_format: OutputFormat::Typed,
            },
        )
        .expect("syntax operation should load the selected catalog");

    assert_eq!(response.operation, "syntax");
    assert_eq!(response.payload["language"], "python");
    assert_eq!(
        response.payload["grammar_version"],
        "tree_sitter_python@0.25.0"
    );
}

#[test]
fn health_schema_documents_explicit_default_false_quiescence() {
    let descriptor = ApiCore::new()
        .operations()
        .into_iter()
        .find(|descriptor| descriptor.id == "health")
        .unwrap();
    let schema = (descriptor.request_schema)();
    assert_eq!(schema["confirm_legacy_quiescence"]["type"], "boolean");
    assert_eq!(schema["confirm_legacy_quiescence"]["default"], false);
    assert!(schema["confirm_legacy_quiescence"]["description"]
        .as_str()
        .unwrap()
        .contains("stopped and upgraded"));
    let payload =
        super::health::maintenance_health_payload(&crate::protocol::MaintenanceSummary::default());
    assert!(payload["bytes"]["total"]["allocated_bytes"].is_null());
    assert_eq!(
        payload["reasons"],
        serde_json::json!(["maintenance_not_observed"])
    );
}

#[test]
fn duplicate_operations_are_rejected_in_registration() {
    let core = ApiCore::new();
    let descriptor = core
        .operations()
        .into_iter()
        .find(|descriptor| descriptor.id == "health")
        .expect("health descriptor should exist");
    let result =
        std::panic::catch_unwind(|| super::registry::build_registry([descriptor, descriptor]));
    assert!(result.is_err());
}

#[test]
fn unknown_operation_request_is_rejected() {
    let core = ApiCore::new();
    let unsupported = OperationRequest::Catalog {
        kind: "_missing_".to_string(),
        group: None,
        output_format: crate::api::contracts::OutputFormat::Typed,
    };
    let error = core
        .execute(&unsupported)
        .expect_err("unknown operation should be rejected");
    assert_eq!(error.code, "unsupported_operation");
    assert!(!error.retryable);
}

#[test]
fn legacy_setup_returns_structured_reinstall_error() {
    let root = unique_temp_dir("codebase-graph-api-legacy-setup");
    fs::create_dir_all(&root).unwrap();
    write_legacy_install_config(&root);

    let error = ApiCore::new()
        .execute(&OperationRequest::Setup(RepositoryLifecycleRequest {
            repo: RepoSelector {
                repo_root: Some(root.clone()),
                config_path: None,
                db_path: None,
                manifest_path: None,
            },
            action: "setup".to_string(),
            output_format: OutputFormat::Typed,
            dry_run: false,
            mcp_client: Some("none".to_string()),
            agent_hooks: "none".to_string(),
            mcp_config_path: None,
            instructions_target: Some("skip".to_string()),
            skip_mcp_config: true,
            mcp_transport: crate::api::McpTransport::Auto,
            mcp_daemon_port: None,
            mode: "full".to_string(),
            include_fts: false,
        }))
        .expect_err("legacy setup should require reinstall");

    assert_eq!(error.code, "legacy_storage_requires_reinstall");
    assert!(!error.retryable);
    assert!(error
        .message
        .contains("codebase-graph reinstall --repo-root"));
    let details = error
        .details
        .expect("legacy rejection should include details");
    assert_eq!(details["schema_version"], 1);
    assert!(details["remediation"]
        .as_str()
        .unwrap()
        .contains("codebase-graph reinstall --repo-root"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn legacy_materialize_rejects_but_plan_is_still_allowed() {
    let root = unique_temp_dir("codebase-graph-api-legacy-plan");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("service.py"), "def helper():\n    return 1\n").unwrap();
    write_legacy_install_config(&root);
    let repo = RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    };

    let materialize_error = ApiCore::new()
        .execute(&OperationRequest::Materialize(MaterializationRequest {
            repo: repo.clone(),
            native_request_path: None,
            source_root: None,
            mode: "full".to_string(),
            include_fts: false,
            use_git: false,
            git_diff: false,
            git_base: None,
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
            candidate_paths: Vec::new(),
            parallel: false,
            spill_chunk_mib: None,
            max_parallelism: None,
            progress: false,
            output_format: OutputFormat::Typed,
        }))
        .expect_err("legacy materialize should require reinstall");
    assert_eq!(materialize_error.code, "legacy_storage_requires_reinstall");

    let plan = ApiCore::new()
        .execute(&OperationRequest::Plan(MaterializationRequest {
            repo,
            native_request_path: None,
            source_root: None,
            mode: "full".to_string(),
            include_fts: false,
            use_git: false,
            git_diff: false,
            git_base: None,
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
            candidate_paths: Vec::new(),
            parallel: false,
            spill_chunk_mib: None,
            max_parallelism: None,
            progress: false,
            output_format: OutputFormat::Typed,
        }))
        .expect("legacy plan should remain readable");
    assert_eq!(plan.operation, "plan");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn resolve_operation_returns_registered_descriptor_and_handler() {
    let core = ApiCore::new();
    let operation = core
        .resolve_operation("schema")
        .expect("schema should be registered");
    assert_eq!(operation.descriptor.id, "schema");
    let response = (operation.handler)(
        &OperationRequest::Catalog {
            kind: "schema".to_string(),
            group: None,
            output_format: crate::api::contracts::OutputFormat::Typed,
        },
        None,
    )
    .expect("registered schema handler should execute");
    assert_eq!(response.operation, "schema");
}

#[test]
fn resolve_mcp_operation_uses_registered_operation_metadata() {
    let core = ApiCore::new();
    let operation = core
        .resolve_mcp_operation("graph_search")
        .expect("registered MCP operation should resolve");
    assert_eq!(operation.id, "search");
    assert!(core.resolve_mcp_operation("graph_missing").is_none());
}

#[test]
fn mcp_install_operation_preserves_unrelated_client_configuration() {
    let root = unique_temp_dir("codebase-graph-api-mcp-install");
    let client_config = root.join("client").join("mcp.json");
    fs::create_dir_all(client_config.parent().unwrap()).unwrap();
    fs::write(
        &client_config,
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "unrelated": {"command": "keep", "args": []}
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let response = ApiCore::new()
        .execute(&OperationRequest::InstallMcp(McpInstallRequest {
            repo: RepoSelector {
                repo_root: Some(root.clone()),
                config_path: None,
                db_path: None,
                manifest_path: None,
            },
            client: "generic".to_string(),
            scope: "local".to_string(),
            name: Some("codebase_graph_test".to_string()),
            client_config_path: Some(client_config.clone()),
            agent_hooks: "none".to_string(),
            dry_run: false,
            transport: crate::api::McpTransport::Stdio,
            daemon_port: None,
            output_format: OutputFormat::Typed,
        }))
        .expect("API MCP install should succeed");

    assert_eq!(response.operation, "mcp-install");
    assert_eq!(response.payload["action"], "updated");
    let payload: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&client_config).unwrap()).unwrap();
    assert_eq!(payload["mcpServers"]["unrelated"]["command"], "keep");
    assert_eq!(
        payload["mcpServers"]["codebase_graph_test"]["command"],
        std::env::current_exe().unwrap().to_str().unwrap()
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn generic_mcp_server_registration_preserves_configuration_with_short_arguments() {
    let root = unique_temp_dir("codebase-graph-generic-mcp-server");
    let client_config = root.join("client").join("mcp.json");
    fs::create_dir_all(client_config.parent().unwrap()).unwrap();
    fs::write(
        &client_config,
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "unrelated": {"command": "keep", "args": []}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let knowledge = root.join("knowledge");
    let descriptor = McpServerDescriptor {
        name: "k_wiki_test".to_string(),
        command: "k-wiki".to_string(),
        args: vec!["mcp".to_string(), knowledge.to_string_lossy().to_string()],
        repo_root: root.clone(),
        timeout: 60,
        setup_config_path: None,
        tool_policy: Some("knowledge_wiki".to_string()),
        manual_http_metadata: None,
    };
    let options = McpClientInstallOptions {
        client: "generic".to_string(),
        scope: "local".to_string(),
        client_config_path: Some(client_config.clone()),
        dry_run: false,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::Replace,
        legacy_server_names: Vec::new(),
    };

    let response = install_mcp_server(&descriptor, &options).expect("register MCP server");
    assert_eq!(response["action"], "updated");
    let payload: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&client_config).unwrap()).unwrap();
    assert_eq!(payload["mcpServers"]["unrelated"]["command"], "keep");
    assert_eq!(payload["mcpServers"]["k_wiki_test"]["command"], "k-wiki");
    assert_eq!(
        payload["mcpServers"]["k_wiki_test"]["args"],
        json!(["mcp", knowledge.to_string_lossy().to_string()])
    );

    let repeat = install_mcp_server(&descriptor, &options).expect("reuse MCP registration");
    assert_eq!(repeat["action"], "unchanged");
    let _ = fs::remove_dir_all(root);
}

fn refresh_status_for_health_test() -> serde_json::Value {
    json!({
        "enabled": true,
        "task_alive": true,
        "state": "running",
        "effective_root": "/tmp/repo",
        "pending": false,
        "last_successful_reconciliation_unix_ms": 1_000,
        "oldest_pending_unix_ms": null,
        "next_retry_unix_ms": null,
        "dirty_epoch": 4,
        "reconciled_epoch": 4,
        "last_error": null,
    })
}

#[test]
fn refresh_health_classification_requires_live_acknowledged_reconciliation() {
    let healthy = refresh_status_for_health_test();
    let summary = refresh_health_payload(Some(&healthy), true, 1_100);
    assert_eq!(summary["freshness"], "current");
    assert_eq!(summary["readiness"], "ready");

    let mut pending = healthy.clone();
    pending["dirty_epoch"] = json!(5);
    pending["pending"] = json!(false);
    let summary = refresh_health_payload(Some(&pending), true, 1_100);
    assert_eq!(summary["freshness"], "pending");
    assert_eq!(summary["pending"], true);

    let mut overdue = healthy.clone();
    overdue["reconcile_interval_ms"] = json!(50);
    let summary = refresh_health_payload(Some(&overdue), true, 1_100);
    assert_eq!(summary["freshness"], "overdue");

    let mut disabled = healthy;
    disabled["enabled"] = json!(false);
    disabled["state"] = json!("disabled");
    disabled["task_alive"] = json!(false);
    let summary = refresh_health_payload(Some(&disabled), true, 1_100);
    assert_eq!(summary["freshness"], "unknown");
    assert_eq!(summary["readiness"], "disabled");

    let summary = refresh_health_payload(None, true, 1_100);
    assert_eq!(summary["freshness"], "unknown");
    assert_eq!(summary["readiness"], "unknown");

    let mut standby = refresh_status_for_health_test();
    standby["state"] = json!("standby");
    let summary = refresh_health_payload(Some(&standby), true, 1_100);
    assert_eq!(summary["freshness"], "unknown");
    assert_eq!(summary["readiness"], "standby");

    let summary = refresh_health_payload(Some(&refresh_status_for_health_test()), false, 1_100);
    assert_eq!(summary["freshness"], "unknown");

    let mut future = refresh_status_for_health_test();
    future["last_successful_reconciliation_unix_ms"] = json!(2_000);
    let summary = refresh_health_payload(Some(&future), true, 1_100);
    assert_eq!(summary["freshness"], "unknown");
}

#[test]
fn maintenance_projection_keeps_publication_errors_and_replaces_the_deferred_reason() {
    use super::maintenance::attach_maintenance_projection;
    use crate::api::contracts::OperationResponse;
    use crate::protocol::MaintenanceSummary;

    let mut response = OperationResponse::from_payload(
        "materialize",
        OutputFormat::Typed,
        json!({
            "maintenance": {
                "errors": ["publication cleanup error"],
                "reasons": ["artifact_collection_requires_owned_maintenance", "publication pending"]
            }
        }),
    );
    let summary = MaintenanceSummary {
        errors: vec!["maintenance error".into()],
        reasons: vec!["maintenance pending".into()],
        ..MaintenanceSummary::default()
    };
    attach_maintenance_projection(&mut response, &summary);
    assert_eq!(
        response.payload["maintenance"]["errors"],
        json!(["publication cleanup error", "maintenance error"])
    );
    assert_eq!(
        response.payload["maintenance"]["reasons"],
        json!(["publication pending", "maintenance pending"])
    );
}
