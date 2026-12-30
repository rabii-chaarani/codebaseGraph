use super::{normalize_request, required_fields, validate_request};
use crate::api::contracts::{
    MaterializationRequest, McpInstallRequest, OperationInvocation, OperationRequest, OutputFormat,
    RepoSelector,
};
use serde_json::json;
#[test]
fn normalize_request_applies_canonical_defaults() {
    let normalized = normalize_request(&OperationRequest::Materialize(MaterializationRequest {
        source_root: Some(" ./repository ".to_string()),
        parallel: true,
        ..crate::api::test_request::materialization(RepoSelector::default(), "", true, None)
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
        output_format: OutputFormat::Typed,
    });
    let error = validate_request(&invalid).expect_err("invalid hook policy should fail");
    assert_eq!(error.code, "invalid_agent_hooks");
}

#[test]
fn operation_schema_requirements_share_normalization_policy() {
    assert!(required_fields("search").is_empty());
    assert_eq!(required_fields("query"), ["language", "query"]);
    assert_eq!(required_fields("syntax"), ["language"]);
    assert!(required_fields("context").is_empty());
}

fn impact(
    arguments: serde_json::Value,
) -> Result<crate::api::OperationResponse, crate::api::ApiError> {
    crate::api::CodebaseGraphApi::new().execute_invocation(
        "change_impact",
        &OperationInvocation {
            repo: RepoSelector::default(),
            arguments,
            output_format: OutputFormat::Typed,
        },
    )
}

#[test]
fn change_impact_rejects_previously_valid_selectors() {
    for args in [
        json!({"query":"invoice"}),
        json!({"node_id":"f","node_type":"Function","max_depth":0}),
    ] {
        assert_eq!(impact(args).unwrap_err().code, "unsupported_operation");
    }
}

#[test]
fn change_impact_rejects_ambiguous_or_invalid_arguments() {
    for args in [
        json!({}),
        json!({"node_id":"f"}),
        json!({"node_type":"Function"}),
        json!({"query":" "}),
        json!({"query":1}),
        json!({"query":"x","node_id":"f","node_type":"Function"}),
        json!({"query":"x","layer":"semantic"}),
        json!({"query":"x","profile":"brief"}),
        json!({"query":"x","budget":-1}),
        json!({"query":"x","limit":0}),
        json!({"query":"x","context_limit":false}),
        json!({"query":"x","detail":"unknown"}),
        json!({"query":"x","max_depth":1.5}),
        json!({"query":"x","unsupported":true}),
    ] {
        assert!(impact(args.clone()).is_err(), "{args}");
    }
    assert!(impact(json!({"query":"x","budget":0,"context_limit":0})).is_err());
}
