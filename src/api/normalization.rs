mod lookup;
mod read_defaults;
use crate::api::contracts::{
    ApiError, ContextRequest, HealthRequest, MaterializationRequest, McpInstallRequest,
    OperationInvocation, OperationRequest, QueryRequest, RefreshRequest,
    RepositoryLifecycleRequest, SearchRequest,
};
use crate::api::lifecycle::{expand_path, supported_mcp_clients};
use crate::api::materialization::MaterializeOptions;
use serde_json::json;

pub(crate) const DEFAULT_PROFILE: &str = "brief";
pub(crate) const DEFAULT_LAYER: &str = "semantic";
pub(crate) const DEFAULT_DETAIL: &str = "standard";
pub(crate) const DEFAULT_SEARCH_LIMIT: usize = 3;
pub(crate) const DEFAULT_SEARCH_BUDGET: usize = 600;
pub(crate) const DEFAULT_CONTEXT_LIMIT: usize = 3;
pub(crate) const DEFAULT_QUERY_LIMIT: usize = 100;
const DEFAULT_MATERIALIZATION_MODE: &str = "changed";

mod prepare;
pub(crate) use prepare::prepare_operation_request;
mod arguments;
mod health;
mod read;
use arguments::*;
mod defaults;
pub(crate) use defaults::normalize_request;
pub(crate) fn normalize_materialize_options(options: &mut MaterializeOptions) {
    default_string(&mut options.mode, DEFAULT_MATERIALIZATION_MODE);
    normalize_paths(&mut options.candidate_paths);
}

pub(crate) fn validate_request(request: &OperationRequest) -> Result<(), ApiError> {
    match request {
        OperationRequest::Search(request) => {
            validate_search_fields(&request.query, &request.detail, request.limit)?;
            validate_graph_layer(&request.layer)
        }
        OperationRequest::Context(request) => {
            if request.node_id.is_some() != request.node_type.is_some() {
                return Err(ApiError::new(
                    "invalid_node_reference",
                    "context operation requires both node_id and node_type",
                ));
            }
            if request.query.is_none() && request.node_id.is_none() {
                return Err(ApiError::new(
                    "missing_query",
                    "context operation requires a query or explicit node reference",
                ));
            }
            validate_detail_and_limit(&request.detail, request.limit)?;
            validate_graph_layer(&request.layer)?;
            validate_context_layer_target(&request.layer, request.node_type.as_deref())
        }
        OperationRequest::Query(request) => {
            if request.statement.is_empty() {
                return Err(ApiError::new(
                    "missing_query",
                    "graph_query requires a non-empty statement",
                ));
            }
            if request.limit == 0 || request.limit > 1000 {
                return Err(ApiError::new(
                    "invalid_limit",
                    "graph_query limit must be between 1 and 1000",
                ));
            }
            if !request.parameters.is_object() {
                return Err(ApiError::new(
                    "query_invalid_parameters",
                    "query parameters must be an object",
                ));
            }
            Ok(())
        }
        OperationRequest::Materialize(request) | OperationRequest::Plan(request) => {
            validate_materialization_fields(&request.mode, "materialization")
        }
        OperationRequest::Refresh(request) => {
            validate_materialization_fields(&request.mode, "refresh")
        }
        OperationRequest::Setup(request) => validate_lifecycle(request, "setup"),
        OperationRequest::Reinstall(request) => validate_lifecycle(request, "reinstall"),
        OperationRequest::Uninstall(request) => validate_lifecycle(request, "uninstall"),
        OperationRequest::InstallMcp(request) => validate_mcp_install(request),
        OperationRequest::Catalog { kind, group, .. } => {
            if kind.is_empty() {
                Err(ApiError::new(
                    "invalid_catalog_kind",
                    "catalog kind must not be empty",
                ))
            } else if kind == "syntax" && group.is_none() {
                Err(ApiError::new(
                    "invalid_catalog_group",
                    "syntax catalog requires a language",
                ))
            } else {
                Ok(())
            }
        }
        OperationRequest::Health(_) => Ok(()),
    }
}

fn validate_graph_layer(layer: &str) -> Result<(), ApiError> {
    if matches!(layer, "semantic" | "syntax" | "hybrid") {
        Ok(())
    } else {
        Err(ApiError::new(
            "invalid_graph_layer",
            "graph layer must be one of semantic, syntax, or hybrid",
        ))
    }
}

fn validate_context_layer_target(layer: &str, node_type: Option<&str>) -> Result<(), ApiError> {
    match (layer, node_type) {
        ("semantic", Some("SyntaxCapture")) => Err(ApiError::new(
            "invalid_graph_layer_target",
            "semantic context does not accept SyntaxCapture targets",
        )),
        ("syntax", Some(node_type)) if node_type != "SyntaxCapture" => Err(ApiError::new(
            "invalid_graph_layer_target",
            "syntax context requires a SyntaxCapture target",
        )),
        _ => Ok(()),
    }
}

pub(crate) fn required_fields(operation_id: &str) -> &'static [&'static str] {
    match operation_id {
        "search" => &["query"],
        "query" => &["statement"],
        "syntax" => &["language"],
        _ => &[],
    }
}

mod materialize;
use materialize::*;
mod install;
use install::*;
mod hooks;
use hooks::*;

fn validate_search_fields(query: &str, detail: &str, limit: usize) -> Result<(), ApiError> {
    if query.trim().is_empty() {
        return Err(ApiError::new(
            "missing_query",
            "Search query must not be empty",
        ));
    }
    validate_detail_and_limit(detail, limit)
}

fn validate_detail_and_limit(detail: &str, limit: usize) -> Result<(), ApiError> {
    if detail != "standard" && detail != "slim" {
        return Err(ApiError::new(
            "invalid_detail",
            "detail must be standard or slim",
        ));
    }
    if limit == 0 {
        return Err(ApiError::new(
            "invalid_limit",
            "search limit must be greater than zero",
        ));
    }
    Ok(())
}

fn validate_materialization_fields(mode: &str, operation: &str) -> Result<(), ApiError> {
    if mode != "full" && mode != "changed" {
        return Err(ApiError::new(
            "invalid_materialization_mode",
            format!("{operation} mode must be full or changed"),
        ));
    }
    Ok(())
}

fn validate_lifecycle(
    request: &RepositoryLifecycleRequest,
    expected_action: &str,
) -> Result<(), ApiError> {
    if request.action != expected_action {
        return Err(ApiError::new(
            "invalid_lifecycle_action",
            format!(
                "lifecycle request action {} does not match {expected_action}",
                request.action
            ),
        ));
    }
    validate_materialization_fields(&request.mode, expected_action)?;
    validate_agent_hooks_selection(&request.agent_hooks)?;
    if let Some(client) = request.mcp_client.as_deref() {
        let special_allowed = match expected_action {
            "uninstall" => client == "all",
            _ => client == "none",
        };
        if !special_allowed && !supported_mcp_clients().contains(&client) {
            return Err(ApiError::new(
                "invalid_mcp_client",
                format!("unsupported MCP client: {client}"),
            ));
        }
    }
    if request.mcp_daemon_port == Some(0) {
        return Err(ApiError::new(
            "invalid_mcp_daemon_port",
            "MCP daemon port must be between 1 and 65535",
        ));
    }
    Ok(())
}

fn validate_mcp_install(request: &McpInstallRequest) -> Result<(), ApiError> {
    validate_agent_hooks_selection(&request.agent_hooks)?;
    if request.client != "all" && !supported_mcp_clients().contains(&request.client.as_str()) {
        return Err(ApiError::new(
            "invalid_mcp_client",
            format!("unsupported MCP client: {}", request.client),
        ));
    }
    if !matches!(request.scope.as_str(), "local" | "user" | "project") {
        return Err(ApiError::new(
            "invalid_mcp_scope",
            "MCP install scope must be local, user, or project",
        ));
    }
    if request.client == "all" && request.client_config_path.is_some() {
        return Err(ApiError::new(
            "invalid_mcp_config_path",
            "client_config_path requires one selected MCP client",
        ));
    }
    if request.daemon_port == Some(0) {
        return Err(ApiError::new(
            "invalid_mcp_daemon_port",
            "MCP daemon port must be between 1 and 65535",
        ));
    }
    Ok(())
}

mod strings;
use strings::*;

#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn health_confirmation_rejects_numeric_flags() {
    assert!(health::confirm(&json!({"confirm_legacy_quiescence":1})).is_err());
    assert!(!health::confirm(&json!({})).unwrap());
}

#[cfg(test)]
#[test]
fn normalize_paths_trims_sorts_and_deduplicates() {
    let mut paths = vec!["./b".into(), "a".into(), " b ".into(), " ".into()];
    strings::normalize_paths(&mut paths);
    assert_eq!(paths, ["a", "b"]);
}
