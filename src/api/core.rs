mod completion;
mod confirmation;
mod handlers;
mod health;
mod maintenance;
mod materialize;
mod read;
mod registry;
mod summary;

pub use registry::OperationDescriptor;

use self::maintenance::{
    attach_maintenance_projection, transient_maintenance, MaintenanceCompletion,
};
use self::materialize::execute_isolated_materialization;
use self::registry::dispatch_operation;
use crate::api::context::{resolve_runtime, resolve_runtime_for_rebuild};
use crate::api::contracts::{ApiError, OperationInvocation, OperationRequest, OperationResponse};
use crate::api::normalization::{normalize_request, prepare_operation_request, validate_request};
use crate::api::presenter::present_operation_response;
use crate::api::refresh::RefreshState;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct ApiCore {
    refresh: Option<Arc<RefreshState>>,
    isolate_materialization: bool,
    maintenance: Option<
        crate::storage::maintenance::MaintenanceClient<
            Arc<crate::coordinator::ExecutionDispatcher>,
        >,
    >,
    maintenance_unavailable:
        Option<crate::storage::maintenance::collection::scheduler::DriverError>,
}

impl ApiCore {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub(crate) fn for_coordinator(refresh: Option<Arc<RefreshState>>) -> Self {
        Self {
            refresh,
            isolate_materialization: true,
            maintenance: None,
            maintenance_unavailable: None,
        }
    }

    pub(crate) fn for_coordinator_with_maintenance(
        refresh: Option<Arc<RefreshState>>,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<
                Arc<crate::coordinator::ExecutionDispatcher>,
            >,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> Self {
        Self {
            refresh,
            isolate_materialization: true,
            maintenance,
            maintenance_unavailable: unavailable,
        }
    }

    pub fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
        self.execute_with_legacy_confirmation(request, None)
    }
    fn execute_inner(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
        let mut request = normalize_request(request);
        if let (Some(refresh), OperationRequest::Health(health)) = (&self.refresh, &mut request) {
            if health.refresh_status.is_none() {
                health.refresh_status = Some(refresh.as_json());
            }
        }
        validate_request(&request)?;
        let operation = self
            .resolve_operation(request.operation_name())
            .ok_or_else(|| {
                ApiError::new(
                    "unsupported_operation",
                    format!("unsupported operation: {}", request.operation_name()),
                )
            })?;
        let mut runtime = request
            .repo_selector()
            .map(|selector| {
                if matches!(&request, OperationRequest::Materialize(materialize) if materialize.mode == "full") {
                    resolve_runtime_for_rebuild(selector)
                } else {
                    resolve_runtime(selector)
                }
            })
            .transpose()
            .map_err(|error| ApiError::new("runtime_resolution_failed", error))?;
        if operation_requires_graph_write(&request) {
            if let Some(runtime) = runtime.as_mut() {
                runtime.require_graph_write().map_err(|message| {
                    ApiError::new("legacy_storage_requires_reinstall", message)
                        .with_details(serde_json::json!({
                            "schema_version": 1,
                            "remediation": format!(
                                "codebase-graph reinstall --repo-root {}",
                                runtime.repo_root.display()
                            ),
                        }))
                        .retryable(false)
                })?;
            }
        }
        if operation_may_replace_graph_state(&request) {
            if let Some(runtime) = runtime.as_mut() {
                runtime.active_read = None;
                runtime.direct_read = None;
            }
        }
        let response = if self.isolate_materialization {
            match (&request, runtime.as_ref()) {
                (OperationRequest::Materialize(request), Some(runtime)) => {
                    execute_isolated_materialization(request, runtime, self.refresh.as_deref())?
                }
                _ => dispatch_operation(&request, &operation, runtime.as_ref())?,
            }
        } else {
            dispatch_operation(&request, &operation, runtime.as_ref())?
        };
        Ok(response)
    }

    pub(crate) fn prepare_legacy_confirmation_request(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<Option<bool>, ApiError> {
        let request = prepare_operation_request(operation_id, invocation)?;
        if !matches!(request, OperationRequest::Health(ref health) if health.confirm_legacy_quiescence)
        {
            return Ok(None);
        }
        Ok(Some(self.maintenance.as_ref().is_some_and(|maintenance| {
            maintenance.request(
                crate::storage::maintenance::collection::scheduler::Trigger::Health,
                true,
            ) == crate::storage::maintenance::collection::scheduler::RequestDisposition::Enqueued
        })))
    }
    pub(crate) fn execute_invocation_with_legacy_confirmation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        handled: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        let request = prepare_operation_request(operation_id, invocation)?;
        self.execute_with_legacy_confirmation(&request, handled)
    }

    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        let request = prepare_operation_request(operation_id, invocation)?;
        self.execute(&request)
    }
}

fn operation_requires_graph_write(request: &OperationRequest) -> bool {
    matches!(
        request,
        OperationRequest::Materialize(_)
            | OperationRequest::Setup(_)
            | OperationRequest::Refresh(_)
    )
}

fn operation_may_replace_graph_state(request: &OperationRequest) -> bool {
    operation_requires_graph_write(request)
        || matches!(
            request,
            OperationRequest::Reinstall(_) | OperationRequest::Uninstall(_)
        )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[test]
fn catalog_does_not_receive_maintenance_projection() {
    let request = OperationRequest::Catalog {
        kind: "schema".into(),
        group: None,
        output_format: crate::api::contracts::OutputFormat::Typed,
    };
    assert!(!completion::projects(&request));
}
