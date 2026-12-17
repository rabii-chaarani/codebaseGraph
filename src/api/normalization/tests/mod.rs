use super::{
    normalize_request, prepare_operation_request, required_fields, validate_request,
    DEFAULT_CONTEXT_LIMIT, DEFAULT_DETAIL, DEFAULT_LAYER, DEFAULT_PROFILE, DEFAULT_QUERY_LIMIT,
    DEFAULT_SEARCH_BUDGET, DEFAULT_SEARCH_LIMIT,
};
use crate::api::contracts::{
    ContextRequest, MaterializationRequest, McpInstallRequest, OperationInvocation,
    OperationRequest, OutputFormat, RepoSelector, SearchRequest,
};
use serde_json::json;

#[test]
fn health_confirmation_defaults_false_and_accepts_only_explicit_booleans() {
    for (arguments, expected) in [
        (json!({}), false),
        (json!({"confirm_legacy_quiescence": false}), false),
        (json!({"confirm_legacy_quiescence": true}), true),
    ] {
        let invocation = OperationInvocation {
            repo: RepoSelector::default(),
            arguments,
            output_format: OutputFormat::Typed,
        };
        let OperationRequest::Health(request) =
            prepare_operation_request("health", &invocation).unwrap()
        else {
            panic!("health request expected");
        };
        assert_eq!(request.confirm_legacy_quiescence, expected);
    }
    for value in [json!(null), json!("true"), json!(1), json!([]), json!({})] {
        let invocation = OperationInvocation {
            repo: RepoSelector::default(),
            arguments: json!({"confirm_legacy_quiescence": value}),
            output_format: OutputFormat::Typed,
        };
        let error = prepare_operation_request("health", &invocation).unwrap_err();
        assert_eq!(error.code, "invalid_request");
        assert!(error.message.contains("must be a boolean"));
    }
}

#[test]
fn normalize_request_applies_canonical_defaults() {
    let normalized = normalize_request(&OperationRequest::Search(SearchRequest {
        repo: RepoSelector::default(),
        query: "needle".to_string(),
        layer: " HYBRID ".to_string(),
        profile: " ".to_string(),
        limit: 3,
        budget: 600,
        context_limit: 3,
        max_depth: None,
        detail: String::new(),
        output_format: OutputFormat::Typed,
    }));

    let OperationRequest::Search(search) = normalized else {
        panic!("search request should remain a search request");
    };
    assert_eq!(search.profile, "brief");
    assert_eq!(search.layer, "hybrid");
    assert_eq!(search.detail, "standard");

    let normalized = normalize_request(&OperationRequest::Materialize(MaterializationRequest {
        repo: RepoSelector::default(),
        native_request_path: None,
        source_root: Some(" ./repository ".to_string()),
        mode: String::new(),
        include_fts: true,
        use_git: false,
        git_diff: false,
        git_base: None,
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        candidate_paths: Vec::new(),
        parallel: true,
        spill_chunk_mib: None,
        max_parallelism: None,
        progress: false,
        output_format: OutputFormat::Typed,
    }));
    let OperationRequest::Materialize(materialization) = normalized else {
        panic!("materialization request should remain a materialization request");
    };
    assert_eq!(materialization.mode, "changed");
    assert_eq!(
        materialization.repo.repo_root,
        Some(std::path::PathBuf::from("./repository"))
    );
}

#[test]
fn prepare_operation_request_applies_canonical_registered_input_defaults() {
    let invocation = OperationInvocation {
        repo: RepoSelector::default(),
        arguments: json!({"query": "needle"}),
        output_format: OutputFormat::Typed,
    };

    let request = prepare_operation_request("search", &invocation)
        .expect("registered search input should prepare");
    let OperationRequest::Search(search) = request else {
        panic!("registered search input should produce a search request");
    };
    assert_eq!(search.profile, DEFAULT_PROFILE);
    assert_eq!(search.detail, DEFAULT_DETAIL);
    assert_eq!(search.limit, DEFAULT_SEARCH_LIMIT);
    assert_eq!(search.budget, DEFAULT_SEARCH_BUDGET);
    assert_eq!(search.context_limit, DEFAULT_CONTEXT_LIMIT);
    assert_eq!(search.layer, DEFAULT_LAYER);

    let query = prepare_operation_request(
        "query",
        &OperationInvocation {
            arguments: json!({"statement": "MATCH (n) RETURN n"}),
            ..invocation.clone()
        },
    )
    .expect("registered query input should prepare");
    let OperationRequest::Query(query) = query else {
        panic!("registered query input should produce a query request");
    };
    assert_eq!(query.limit, DEFAULT_QUERY_LIMIT);
    assert_eq!(query.parameters, json!({}));

    let syntax = prepare_operation_request(
        "syntax",
        &OperationInvocation {
            arguments: json!({"language": " rust "}),
            ..invocation
        },
    )
    .expect("registered syntax input should prepare");
    let OperationRequest::Catalog { kind, group, .. } = syntax else {
        panic!("registered syntax input should produce a catalog request");
    };
    assert_eq!(kind, "syntax");
    assert_eq!(group.as_deref(), Some("rust"));
}

#[test]
fn validate_request_rejects_invalid_operation_rules_before_execution() {
    let error = validate_request(&OperationRequest::Context(ContextRequest {
        repo: RepoSelector::default(),
        query: None,
        layer: "semantic".to_string(),
        profile: "brief".to_string(),
        limit: 3,
        budget: 600,
        context_limit: 3,
        max_depth: None,
        detail: "standard".to_string(),
        node_id: Some("Function:1".to_string()),
        node_type: None,
        output_format: OutputFormat::Typed,
    }))
    .expect_err("partial node reference should be rejected");

    assert_eq!(error.code, "invalid_node_reference");

    let invalid_layer = validate_request(&OperationRequest::Search(SearchRequest {
        repo: RepoSelector::default(),
        query: "needle".to_string(),
        layer: "raw".to_string(),
        profile: "brief".to_string(),
        limit: 3,
        budget: 600,
        context_limit: 3,
        max_depth: None,
        detail: "standard".to_string(),
        output_format: OutputFormat::Typed,
    }))
    .expect_err("unsupported graph layers should be rejected");
    assert_eq!(invalid_layer.code, "invalid_graph_layer");

    let invalid_target = validate_request(&OperationRequest::Context(ContextRequest {
        repo: RepoSelector::default(),
        query: None,
        layer: "semantic".to_string(),
        profile: "brief".to_string(),
        limit: 3,
        budget: 600,
        context_limit: 3,
        max_depth: None,
        detail: "standard".to_string(),
        node_id: Some("SyntaxCapture:1".to_string()),
        node_type: Some("SyntaxCapture".to_string()),
        output_format: OutputFormat::Typed,
    }))
    .expect_err("semantic context should reject syntax targets");
    assert_eq!(invalid_target.code, "invalid_graph_layer_target");

    let invalid_syntax_target = validate_request(&OperationRequest::Context(ContextRequest {
        repo: RepoSelector::default(),
        query: None,
        layer: "syntax".to_string(),
        profile: "brief".to_string(),
        limit: 3,
        budget: 600,
        context_limit: 3,
        max_depth: None,
        detail: "standard".to_string(),
        node_id: Some("Function:1".to_string()),
        node_type: Some("Function".to_string()),
        output_format: OutputFormat::Typed,
    }))
    .expect_err("syntax context should reject semantic targets");
    assert_eq!(invalid_syntax_target.code, "invalid_graph_layer_target");

    let syntax_error = validate_request(&OperationRequest::Catalog {
        kind: "syntax".to_string(),
        group: None,
        output_format: OutputFormat::Typed,
    })
    .expect_err("syntax catalog without a language should be rejected");
    assert_eq!(syntax_error.code, "invalid_catalog_group");
}

#[test]
fn validate_request_rejects_unsupported_mcp_clients_and_scopes() {
    let request = |client: &str, scope: &str| {
        OperationRequest::InstallMcp(McpInstallRequest {
            repo: RepoSelector::default(),
            client: client.to_string(),
            scope: scope.to_string(),
            name: None,
            client_config_path: None,
            agent_hooks: "auto".to_string(),
            dry_run: true,
            transport: crate::api::McpTransport::Auto,
            daemon_port: None,
            output_format: OutputFormat::Typed,
        })
    };

    let client_error = validate_request(&request("unknown-client", "local"))
        .expect_err("unsupported clients should be rejected by the API");
    assert_eq!(client_error.code, "invalid_mcp_client");

    let scope_error = validate_request(&request("generic", "unknown-scope"))
        .expect_err("unsupported scopes should be rejected by the API");
    assert_eq!(scope_error.code, "invalid_mcp_scope");
}

#[test]
fn agent_hook_selection_is_normalized_and_validated() {
    let request = OperationRequest::InstallMcp(McpInstallRequest {
        repo: RepoSelector::default(),
        client: "generic".to_string(),
        scope: "local".to_string(),
        name: None,
        client_config_path: None,
        agent_hooks: "  CLAUDE  ".to_string(),
        dry_run: true,
        transport: crate::api::McpTransport::Auto,
        daemon_port: None,
        output_format: OutputFormat::Typed,
    });
    let normalized = normalize_request(&request);
    let OperationRequest::InstallMcp(normalized) = normalized else {
        panic!("request should remain MCP install");
    };
    assert_eq!(normalized.agent_hooks, "claude");
    assert!(validate_request(&OperationRequest::InstallMcp(normalized)).is_ok());

    let invalid = OperationRequest::InstallMcp(McpInstallRequest {
        repo: RepoSelector::default(),
        client: "generic".to_string(),
        scope: "local".to_string(),
        name: None,
        client_config_path: None,
        agent_hooks: "unsupported".to_string(),
        dry_run: true,
        transport: crate::api::McpTransport::Auto,
        daemon_port: None,
        output_format: OutputFormat::Typed,
    });
    let error = validate_request(&invalid).expect_err("invalid hook policy should fail");
    assert_eq!(error.code, "invalid_agent_hooks");
}

#[test]
fn operation_schema_requirements_share_normalization_policy() {
    assert_eq!(required_fields("search"), ["query"]);
    assert_eq!(required_fields("query"), ["statement"]);
    assert_eq!(required_fields("syntax"), ["language"]);
    assert!(required_fields("context").is_empty());
}
