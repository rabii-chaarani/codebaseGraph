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

mod executor;
pub use executor::OperationExecutor;
mod client;
pub(crate) use client::CoordinatorCodebaseGraphApi;
mod invoke;
mod owner;
#[derive(Debug, Clone)]
pub struct CodebaseGraphApi<C = ApiCore> {
    core: C,
}

mod construct;
mod registry;
#[cfg(test)]
mod tests;
