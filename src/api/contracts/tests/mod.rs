use super::*;
use serde::de::DeserializeOwned;
use serde_json::json;

fn repository() -> RepoSelector {
    RepoSelector {
        repo_root: Some(PathBuf::from("/tmp/repository")),
        config_path: Some(PathBuf::from("/tmp/config.json")),
        db_path: Some(PathBuf::from("/tmp/graph.ldb")),
        manifest_path: Some(PathBuf::from("/tmp/manifest.json")),
    }
}

fn materialization() -> MaterializationRequest {
    MaterializationRequest {
        repo: repository(),
        native_request_path: None,
        source_root: Some("/tmp/repository".to_string()),
        mode: "changed".to_string(),
        include_fts: false,
        use_git: true,
        git_diff: false,
        git_base: None,
        include_patterns: vec!["src/**".to_string()],
        exclude_patterns: vec!["target/**".to_string()],
        candidate_paths: vec!["src/lib.rs".to_string()],
        parallel: true,
        spill_chunk_mib: Some(32),
        max_parallelism: Some(2),
        progress: false,
        output_format: OutputFormat::Typed,
    }
}

fn lifecycle(action: &str) -> RepositoryLifecycleRequest {
    RepositoryLifecycleRequest {
        repo: repository(),
        action: action.to_string(),
        output_format: OutputFormat::Typed,
        dry_run: false,
        mcp_client: Some("none".to_string()),
        agent_hooks: "none".to_string(),
        mcp_config_path: Some(PathBuf::from("/tmp/mcp.json")),
        instructions_target: None,
        skip_mcp_config: true,
        mode: "full".to_string(),
        include_fts: false,
    }
}

fn assert_legacy_semantic_fields_are_rejected<T>(baseline: serde_json::Value)
where
    T: DeserializeOwned,
{
    let mut legacy = baseline.clone();
    let object = legacy.as_object_mut().unwrap();
    object.insert("semantic_enrichment".to_string(), json!(true));
    assert!(serde_json::from_value::<T>(legacy).is_err());
    let mut legacy = baseline;
    legacy["semantic_provider_mode"] = json!("remote");
    assert!(serde_json::from_value::<T>(legacy).is_err());
}

#[test]
fn public_operation_contracts_round_trip_without_transport_types() {
    let requests = vec![
        OperationRequest::Materialize(materialization()),
        OperationRequest::Plan(materialization()),
        OperationRequest::Setup(lifecycle("setup")),
        OperationRequest::Reinstall(lifecycle("reinstall")),
        OperationRequest::Uninstall(lifecycle("uninstall")),
        OperationRequest::InstallMcp(McpInstallRequest {
            repo: repository(),
            client: "generic".to_string(),
            scope: "local".to_string(),
            name: Some("codebase_graph".to_string()),
            client_config_path: Some(PathBuf::from("/tmp/mcp.json")),
            agent_hooks: "none".to_string(),
            dry_run: true,
            output_format: OutputFormat::Typed,
        }),
        OperationRequest::Refresh(refresh_fixture()),
    ];

    for request in requests {
        let encoded = serde_json::to_value(&request).expect("request should serialize");
        let decoded: OperationRequest =
            serde_json::from_value(encoded.clone()).expect("request should deserialize");
        assert_eq!(
            serde_json::to_value(decoded).expect("decoded request should serialize"),
            encoded
        );
    }

    let node = crate::api::SyntaxNodeId {
        path: "src/lib.rs".into(),
        tree_key: "a".repeat(64),
        ordinal: 1,
    };
    let encoded_node = serde_json::to_value(&node).unwrap();
    assert_eq!(
        serde_json::to_value(
            serde_json::from_value::<crate::api::SyntaxNodeId>(encoded_node.clone()).unwrap()
        )
        .unwrap(),
        encoded_node
    );

    let response = OperationResponse::from_payload("search", OutputFormat::Typed, json!({}));
    let encoded_response = serde_json::to_value(&response).unwrap();
    assert_eq!(
        serde_json::to_value(
            serde_json::from_value::<OperationResponse>(encoded_response.clone()).unwrap()
        )
        .unwrap(),
        encoded_response
    );

    let error = ApiError::new("temporary_failure", "try again")
        .with_details(json!({"attempt": 1}))
        .retryable(true);
    let encoded_error = serde_json::to_value(&error).unwrap();
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<ApiError>(encoded_error.clone()).unwrap())
            .unwrap(),
        encoded_error
    );

    let source = crate::api::boundary_tests::module_source("src/api/contracts");
    assert!(!source.contains(&["crate", "::cli"].concat()));
    assert!(!source.contains(&["mcp", "::"].concat()));

    let invocation = OperationInvocation {
        repo: repository(),
        arguments: json!({"query": "needle"}),
        output_format: OutputFormat::Block,
    };
    let encoded = serde_json::to_value(&invocation).expect("invocation should serialize");
    let decoded: OperationInvocation =
        serde_json::from_value(encoded.clone()).expect("invocation should deserialize");
    assert_eq!(
        serde_json::to_value(decoded).expect("decoded invocation should serialize"),
        encoded
    );
}

#[test]
fn public_materialization_lifecycle_and_refresh_requests_reject_retired_fields() {
    assert_legacy_semantic_fields_are_rejected::<MaterializationRequest>(
        serde_json::to_value(materialization()).unwrap(),
    );
    assert_legacy_semantic_fields_are_rejected::<RepositoryLifecycleRequest>(
        serde_json::to_value(lifecycle("setup")).unwrap(),
    );
    assert_legacy_semantic_fields_are_rejected::<RefreshRequest>(
        serde_json::to_value(refresh_fixture()).unwrap(),
    );
}

#[test]
fn contract_boundary_scans_request_methods() {
    let source = crate::api::boundary_tests::module_source("src/api/contracts");
    assert!(source.contains("pub fn operation_name("));
    assert!(source.contains("pub fn repo_selector("));
}

fn refresh_fixture() -> RefreshRequest {
    RefreshRequest {
        repo: repository(),
        paths: vec!["src/lib.rs".to_string()],
        mode: "changed".to_string(),
        include_fts: false,
        parallel: true,
        progress: false,
        output_format: OutputFormat::Typed,
    }
}

#[test]
fn retired_typed_reads_do_not_deserialize() {
    for (id, request) in [
        ("Health", json!({"repo":{},"output_format":"Typed"})),
        ("Catalog", json!({"kind":"schema","output_format":"Typed"})),
        (
            "Query",
            json!({"repo":{},"statement":"RETURN 1","parameters":{},"limit":1,"output_format":"Typed"}),
        ),
        (
            "Search",
            json!({"repo":{},"query":"x","profile":"brief","limit":1,"budget":1,"context_limit":1,"detail":"slim","output_format":"Typed"}),
        ),
        (
            "Context",
            json!({"repo":{},"query":"x","profile":"brief","limit":1,"budget":1,"context_limit":1,"detail":"slim","output_format":"Typed"}),
        ),
    ] {
        assert!(
            serde_json::from_value::<OperationRequest>(json!({"operation":id,"request":request}))
                .is_err(),
            "{id}"
        );
    }
}
