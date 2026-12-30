mod build;
mod handlers;
mod health;
mod materialize;
mod normalize;
mod registry;

pub use registry::OperationDescriptor;

use self::materialize::execute_isolated_materialization;
use self::registry::dispatch_operation;
use crate::api::context::{resolve_runtime, resolve_runtime_for_rebuild};
use crate::api::contracts::{ApiError, OperationInvocation, OperationRequest, OperationResponse};
use crate::api::normalization::{normalize_request, validate_request};
use crate::api::presenter::present_operation_response;
use crate::api::refresh::RefreshState;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct ApiCore {
    refresh: Option<Arc<RefreshState>>,
    maintenance: Option<
        crate::storage::maintenance::MaintenanceClient<
            Arc<crate::coordinator::ExecutionDispatcher>,
        >,
    >,
    maintenance_unavailable:
        Option<crate::storage::maintenance::collection::scheduler::DriverError>,
}

impl ApiCore {
    pub fn execute(&self, request: &OperationRequest) -> Result<OperationResponse, ApiError> {
        self.execute_inner(request)
            .map(|response| present_operation_response(response, request.output_format()))
    }
}
mod execute;
mod invocation;
mod policy;
mod runtime;
use policy::*;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod catalog_tests;
