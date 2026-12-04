use super::health::execute_health;
use super::materialize::{execute_materialization, reject_legacy_write_operation};
use super::read::{execute_context, execute_query, execute_search};
use crate::api::catalog::{filter_catalog, load_catalog};
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, OperationRequest, OperationResponse, OutputFormat};
use crate::api::lifecycle::{
    install_mcp_client, refresh_repository, reinstall_repository, setup_repository,
    uninstall_repository,
};

fn required_runtime<'a>(
    operation: &str,
    runtime: Option<&'a RepoRuntime>,
) -> Result<&'a RepoRuntime, ApiError> {
    runtime.ok_or_else(|| {
        ApiError::new(
            "runtime_resolution_failed",
            format!("{operation} operation requires a repository selector"),
        )
    })
}

fn invalid_request(expected: &str, request: &OperationRequest) -> ApiError {
    ApiError::new(
        "invalid_operation_request",
        format!(
            "operation handler expected {expected}, received {}",
            request.operation_name()
        ),
    )
}

pub(super) fn handle_health(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Health(request) = request else {
        return Err(invalid_request("health", request));
    };
    execute_health(request, required_runtime("health", runtime)?)
}

pub(super) fn handle_search(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Search(request) = request else {
        return Err(invalid_request("search", request));
    };
    execute_search(request, required_runtime("search", runtime)?)
}

pub(super) fn handle_context(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Context(request) = request else {
        return Err(invalid_request("context", request));
    };
    execute_context(request, required_runtime("context", runtime)?)
}

pub(super) fn handle_query(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Query(request) = request else {
        return Err(invalid_request("query", request));
    };
    execute_query(request, required_runtime("query", runtime)?)
}

pub(super) fn handle_materialize(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Materialize(request) = request else {
        return Err(invalid_request("materialize", request));
    };
    execute_materialization(request, required_runtime("materialize", runtime)?, false)
}

pub(super) fn handle_plan(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Plan(request) = request else {
        return Err(invalid_request("plan", request));
    };
    execute_materialization(request, required_runtime("plan", runtime)?, true)
}

pub(super) fn handle_catalog(
    request: &OperationRequest,
    _runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Catalog { kind, group, .. } = request else {
        return Err(invalid_request("catalog", request));
    };
    let mut payload =
        load_catalog(kind).map_err(|error| ApiError::new("invalid_catalog_kind", error))?;
    filter_catalog(kind, &mut payload, group.as_deref())
        .map_err(|error| ApiError::new("invalid_catalog_group", error))?;
    Ok(OperationResponse::from_payload(
        kind,
        OutputFormat::Typed,
        payload,
    ))
}

pub(super) fn handle_setup(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Setup(request) = request else {
        return Err(invalid_request("setup", request));
    };
    let runtime = required_runtime("setup", runtime)?;
    reject_legacy_write_operation(runtime)?;
    Ok(OperationResponse::from_payload(
        "setup",
        OutputFormat::Typed,
        setup_repository(request, runtime)?,
    ))
}

pub(super) fn handle_reinstall(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Reinstall(request) = request else {
        return Err(invalid_request("reinstall", request));
    };
    Ok(OperationResponse::from_payload(
        "reinstall",
        OutputFormat::Typed,
        reinstall_repository(request, required_runtime("reinstall", runtime)?)?,
    ))
}

pub(super) fn handle_uninstall(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Uninstall(request) = request else {
        return Err(invalid_request("uninstall", request));
    };
    Ok(OperationResponse::from_payload(
        "uninstall",
        OutputFormat::Typed,
        uninstall_repository(request, required_runtime("uninstall", runtime)?)?,
    ))
}

pub(super) fn handle_mcp_install(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::InstallMcp(request) = request else {
        return Err(invalid_request("mcp-install", request));
    };
    Ok(OperationResponse::from_payload(
        "mcp-install",
        OutputFormat::Typed,
        install_mcp_client(request, required_runtime("mcp-install", runtime)?)?,
    ))
}

pub(super) fn handle_refresh(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Refresh(request) = request else {
        return Err(invalid_request("refresh", request));
    };
    let runtime = required_runtime("refresh", runtime)?;
    reject_legacy_write_operation(runtime)?;
    Ok(OperationResponse::from_payload(
        "refresh",
        OutputFormat::Typed,
        refresh_repository(request, runtime)?,
    ))
}
