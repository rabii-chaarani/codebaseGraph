mod attempt;
use crate::api::contracts::{OperationRequest, OperationResponse};
use crate::protocol::MaintenanceSummary;
use std::sync::Arc;

/// Declared before execution resources so unwind requests maintenance only
/// after the producer/read stack has released them. Normal completion disarms
/// this fixed handle before projecting its newly queued state.
pub(super) struct MaintenanceCompletion<'a> {
    pub(super) client: Option<
        &'a crate::storage::maintenance::MaintenanceClient<
            Arc<crate::coordinator::ExecutionDispatcher>,
        >,
    >,
}
mod completion;
mod fields;
mod projection;
pub(super) use projection::*;
mod transient;
pub(super) use transient::*;
#[cfg(test)]
mod tests;
