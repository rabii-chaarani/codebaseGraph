use crate::api::ExecutionContext;
use crate::api::{
    contracts::{
        ApiError, MaterializationRequest, OperationInvocation, OperationRequest, OperationResponse,
        RefreshWatchConfig, RefreshWatchObserver, RepoSelector,
    },
    core::{ApiCore, OperationDescriptor},
    refresh::{
        run_refresh_watch, start_refresh_service_with_maintenance, RefreshCancellation,
        RefreshRuntime, RefreshServiceConfig,
    },
};
use crate::coordinator::{CoordinatorApiConfig, CoordinatorClient};

pub trait OperationExecutor {
    fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError>;
}

impl OperationExecutor for ApiCore {
    fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
        ApiCore::execute(self, request)
    }
}

#[derive(Debug, Clone)]
pub struct CodebaseGraphApi<C = ApiCore> {
    core: C,
}

#[derive(Debug, Clone)]
pub(crate) struct CoordinatorCodebaseGraphApi {
    client: CoordinatorClient,
}

impl CoordinatorCodebaseGraphApi {
    pub(crate) fn connect(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
    ) -> Result<Self, String> {
        CoordinatorClient::connect_or_start(CoordinatorApiConfig::new(selector, refresh))
            .map(|client| Self { client })
    }

    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.client.execute_invocation(operation_id, invocation)
    }

    pub(crate) fn execute_invocation_with_context(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        context: ExecutionContext,
    ) -> Result<OperationResponse, ApiError> {
        self.client
            .execute_invocation_with_context(operation_id, invocation, context)
    }

    /// Returns the process-local coordinator executor state when this facade owns it.
    pub(crate) fn active_operation(&self) -> Option<bool> {
        self.client.active_operation()
    }

    pub(crate) fn drain_owned_operation(&self) {
        self.client.drain_owned_operation();
    }
}

impl CodebaseGraphApi<ApiCore> {
    pub fn new() -> Self {
        Self {
            core: ApiCore::new(),
        }
    }

    pub fn operation_descriptors(&self) -> Vec<OperationDescriptor> {
        self.core.operations()
    }

    pub fn resolve_mcp_operation(&self, tool_name: &str) -> Option<OperationDescriptor> {
        self.core.resolve_mcp_operation(tool_name)
    }

    #[cfg(test)]
    pub(crate) fn for_coordinator_owner(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
        cancellation: RefreshCancellation,
    ) -> (Self, Option<RefreshRuntime>) {
        Self::for_coordinator_owner_with_maintenance(selector, refresh, cancellation, None, None)
    }

    pub(crate) fn for_coordinator_owner_with_maintenance(
        selector: RepoSelector,
        refresh: Option<RefreshServiceConfig>,
        cancellation: RefreshCancellation,
        maintenance: Option<
            crate::storage::maintenance::MaintenanceClient<
                std::sync::Arc<crate::coordinator::ExecutionDispatcher>,
            >,
        >,
        unavailable: Option<crate::storage::maintenance::collection::scheduler::DriverError>,
    ) -> (Self, Option<RefreshRuntime>) {
        let runtime = refresh.map(|config| {
            start_refresh_service_with_maintenance(
                selector,
                config,
                cancellation,
                maintenance.clone(),
            )
        });
        let state = runtime.as_ref().map(RefreshRuntime::state);
        (
            Self {
                core: ApiCore::for_coordinator_with_maintenance(state, maintenance, unavailable),
            },
            runtime,
        )
    }

    pub(crate) fn watch_repository(
        &self,
        request: &MaterializationRequest,
        config: RefreshWatchConfig,
        observer: &mut impl RefreshWatchObserver,
    ) -> Result<(), ApiError> {
        let runtime = crate::api::context::resolve_runtime(&request.repo)
            .map_err(|error| ApiError::new("runtime_resolution_failed", error))?;
        runtime
            .require_graph_write()
            .map_err(|message| ApiError::new("legacy_storage_requires_reinstall", message))?;
        run_refresh_watch(request, config, observer)
            .map_err(|error| ApiError::new("refresh_watch_failed", error))
    }

    pub(crate) fn latest_mcp_protocol_version() -> &'static str {
        "2025-11-25"
    }

    pub(crate) fn prepare_legacy_confirmation_request(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<Option<bool>, ApiError> {
        self.core
            .prepare_legacy_confirmation_request(operation_id, invocation)
    }
    pub(crate) fn execute_invocation_with_legacy_confirmation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        handled: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        self.core
            .execute_invocation_with_legacy_confirmation(operation_id, invocation, handled)
    }

    pub fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.core.execute_invocation(operation_id, invocation)
    }
}

impl<C: OperationExecutor> CodebaseGraphApi<C> {
    pub fn execute_operation(
        &self,
        request: &OperationRequest,
    ) -> Result<OperationResponse, ApiError> {
        self.core.execute(request)
    }
}

impl Default for CodebaseGraphApi<ApiCore> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::contracts::OutputFormat;
    use std::cell::Cell;

    struct SpyCore {
        calls: Cell<usize>,
    }

    impl OperationExecutor for SpyCore {
        fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
            self.calls.set(self.calls.get() + 1);
            Ok(OperationResponse::from_payload(
                request.operation_name(),
                request.output_format(),
                serde_json::json!({"ok": true}),
            ))
        }
    }

    #[test]
    fn execute_operation_delegates_exactly_once() {
        let api = CodebaseGraphApi {
            core: SpyCore {
                calls: Cell::new(0),
            },
        };
        let request = OperationRequest::Catalog {
            kind: "schema".to_string(),
            group: None,
            output_format: OutputFormat::Typed,
        };

        let response = api
            .execute_operation(&request)
            .expect("spy operation should succeed");

        assert_eq!(api.core.calls.get(), 1);
        assert_eq!(response.operation, "schema");
    }
}
