mod lookup;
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
pub(crate) fn normalize_request(request: &OperationRequest) -> OperationRequest {
    let mut normalized = request.clone();
    match &mut normalized {
        OperationRequest::Search(request) => {
            request.query = request.query.trim().to_string();
            normalize_layer(&mut request.layer);
            default_string(&mut request.profile, DEFAULT_PROFILE);
            default_string(&mut request.detail, DEFAULT_DETAIL);
        }
        OperationRequest::Context(request) => {
            normalize_layer(&mut request.layer);
            default_string(&mut request.profile, DEFAULT_PROFILE);
            default_string(&mut request.detail, DEFAULT_DETAIL);
            request.query = request
                .query
                .take()
                .map(|query| query.trim().to_string())
                .filter(|query| !query.is_empty());
            request.node_id = normalized_optional_string(request.node_id.take());
            request.node_type = normalized_optional_string(request.node_type.take());
        }
        OperationRequest::Query(request) => {
            request.statement = request.statement.trim().to_string();
        }
        OperationRequest::Materialize(request) | OperationRequest::Plan(request) => {
            normalize_materialization(request);
        }
        OperationRequest::Setup(request)
        | OperationRequest::Reinstall(request)
        | OperationRequest::Uninstall(request) => {
            normalize_lifecycle(request);
        }
        OperationRequest::InstallMcp(request) => normalize_mcp_install(request),
        OperationRequest::Refresh(request) => normalize_refresh(request),
        OperationRequest::Catalog { kind, group, .. } => {
            *kind = kind.trim().to_string();
            *group = normalized_optional_string(group.take());
        }
        OperationRequest::Health(_) => {}
    }
    normalized
}

fn normalize_layer(layer: &mut String) {
    *layer = layer.trim().to_ascii_lowercase();
    default_string(layer, DEFAULT_LAYER);
}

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

fn normalize_materialization(request: &mut MaterializationRequest) {
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    request.source_root = normalized_optional_string(request.source_root.take());
    if request.repo.repo_root.is_none() {
        request.repo.repo_root = request.source_root.as_deref().map(std::path::PathBuf::from);
    }
    request.git_base = normalized_optional_string(request.git_base.take());
    normalize_paths(&mut request.candidate_paths);
}

fn normalize_refresh(request: &mut RefreshRequest) {
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    normalize_paths(&mut request.paths);
}

fn normalize_lifecycle(request: &mut RepositoryLifecycleRequest) {
    request.action = request.action.trim().to_string();
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    request.mcp_client = normalized_optional_string(request.mcp_client.take());
    request.agent_hooks = normalize_agent_hooks_selection(&request.agent_hooks);
    request.instructions_target = normalized_optional_string(request.instructions_target.take());
}

fn normalize_mcp_install(request: &mut McpInstallRequest) {
    request.client = request.client.trim().to_ascii_lowercase();
    request.scope = request.scope.trim().to_ascii_lowercase();
    request.agent_hooks = normalize_agent_hooks_selection(&request.agent_hooks);
    request.name = normalized_optional_string(request.name.take());
    request.client_config_path = request
        .client_config_path
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
    request.repo.repo_root = request
        .repo
        .repo_root
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
    request.repo.config_path = request
        .repo
        .config_path
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
}

fn normalize_agent_hooks_selection(value: &str) -> String {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        "auto".to_string()
    } else {
        normalized
    }
}

fn validate_agent_hooks_selection(value: &str) -> Result<(), ApiError> {
    if matches!(
        value,
        "auto" | "none" | "codex" | "claude" | "github-copilot" | "all"
    ) {
        Ok(())
    } else {
        Err(ApiError::new(
            "invalid_agent_hooks",
            "agent_hooks must be auto, none, codex, claude, github-copilot, or all",
        ))
    }
}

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

fn default_string(value: &mut String, default: &str) {
    let normalized = value.trim();
    *value = if normalized.is_empty() {
        default.to_string()
    } else {
        normalized.to_string()
    };
}

fn normalized_optional_string(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_paths(paths: &mut Vec<String>) {
    for path in paths.iter_mut() {
        *path = path.trim().trim_start_matches("./").replace('\\', "/");
    }
    paths.retain(|path| !path.is_empty());
    paths.sort();
    paths.dedup();
}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn health_confirmation_rejects_numeric_flags() {
    assert!(health::confirm(&json!({"confirm_legacy_quiescence":1})).is_err());
    assert!(!health::confirm(&json!({})).unwrap());
}
