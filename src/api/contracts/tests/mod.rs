use super::*;
use serde::{de::DeserializeOwned, Serialize};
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
        include_fts: true,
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
        mcp_transport: McpTransport::Auto,
        mcp_daemon_port: None,
        mode: "full".to_string(),
        include_fts: true,
    }
}

fn assert_legacy_semantic_fields_are_ignored<T>(baseline: serde_json::Value)
where
    T: Serialize + DeserializeOwned,
{
    let mut legacy = baseline.clone();
    let object = legacy.as_object_mut().unwrap();
    object.insert("semantic_enrichment".to_string(), json!(true));
    object.insert("semantic_provider_mode".to_string(), json!("remote"));

    let decoded = serde_json::from_value::<T>(legacy).unwrap();
    let encoded = serde_json::to_value(decoded).unwrap();
    assert_eq!(encoded, baseline);
    assert!(encoded.get("semantic_enrichment").is_none());
    assert!(encoded.get("semantic_provider_mode").is_none());
}

#[test]
fn older_health_requests_decode_with_confirmation_disabled() {
    let request: HealthRequest = serde_json::from_value(
        json!({"repo": repository(), "refresh_status": null, "output_format": "Typed"}),
    )
    .unwrap();
    assert!(!request.confirm_legacy_quiescence);
    assert!(serde_json::from_value::<HealthRequest>(json!({"repo": repository(), "refresh_status": null, "output_format": "Typed", "confirm_legacy_quiescence": "true"})).is_err());
}

#[test]
fn public_operation_contracts_round_trip_without_transport_types() {
    let requests = vec![
        OperationRequest::Health(HealthRequest {
            repo: repository(),
            confirm_legacy_quiescence: false,
            refresh_status: Some(json!({"running": true})),
            output_format: OutputFormat::Block,
        }),
        OperationRequest::Search(SearchRequest {
            repo: repository(),
            query: "execute operation".to_string(),
            layer: "semantic".to_string(),
            profile: "brief".to_string(),
            limit: 3,
            budget: 600,
            context_limit: 2,
            max_depth: Some(2),
            detail: "slim".to_string(),
            output_format: OutputFormat::Typed,
        }),
        OperationRequest::Context(ContextRequest {
            repo: repository(),
            query: None,
            layer: "hybrid".to_string(),
            profile: "dependencies".to_string(),
            limit: 3,
            budget: 600,
            context_limit: 2,
            max_depth: None,
            detail: "standard".to_string(),
            node_id: Some("node-1".to_string()),
            node_type: Some("Function".to_string()),
            output_format: OutputFormat::Block,
        }),
        OperationRequest::Query(QueryRequest {
            repo: repository(),
            statement: "MATCH (n) RETURN n LIMIT 1".to_string(),
            parameters: json!({}),
            limit: 1,
            output_format: OutputFormat::Typed,
        }),
        OperationRequest::Materialize(materialization()),
        OperationRequest::Plan(materialization()),
        OperationRequest::Catalog {
            kind: "architecture-queries".to_string(),
            group: Some("dependencies".to_string()),
            output_format: OutputFormat::Block,
        },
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
            transport: McpTransport::Auto,
            daemon_port: None,
            output_format: OutputFormat::Typed,
        }),
        OperationRequest::Refresh(RefreshRequest {
            repo: repository(),
            paths: vec!["src/lib.rs".to_string()],
            mode: "changed".to_string(),
            include_fts: true,
            parallel: true,
            progress: false,
            output_format: OutputFormat::Typed,
        }),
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

    let search: SearchRequest = serde_json::from_value(json!({
        "repo": {},
        "query": "needle",
        "profile": "brief",
        "limit": 3,
        "budget": 600,
        "context_limit": 2,
        "max_depth": null,
        "detail": "standard",
        "output_format": "Typed",
    }))
    .expect("older search requests without a layer should deserialize");
    assert_eq!(search.layer, "semantic");

    let node = NodeRef {
        id: "node-1".to_string(),
        kind: "Function".to_string(),
    };
    let encoded_node = serde_json::to_value(&node).unwrap();
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<NodeRef>(encoded_node.clone()).unwrap())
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
fn public_materialization_lifecycle_and_refresh_requests_ignore_retired_fields() {
    assert_legacy_semantic_fields_are_ignored::<MaterializationRequest>(
        serde_json::to_value(materialization()).unwrap(),
    );
    assert_legacy_semantic_fields_are_ignored::<RepositoryLifecycleRequest>(
        serde_json::to_value(lifecycle("setup")).unwrap(),
    );
    assert_legacy_semantic_fields_are_ignored::<RefreshRequest>(
        serde_json::to_value(RefreshRequest {
            repo: repository(),
            paths: vec!["src/lib.rs".to_string()],
            mode: "changed".to_string(),
            include_fts: true,
            parallel: true,
            progress: false,
            output_format: OutputFormat::Typed,
        })
        .unwrap(),
    );
}

#[test]
fn contract_boundary_scans_request_methods() {
    let source = crate::api::boundary_tests::module_source("src/api/contracts");
    assert!(source.contains("pub fn operation_name("));
    assert!(source.contains("pub fn repo_selector("));
}
