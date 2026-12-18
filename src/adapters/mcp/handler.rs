mod budget;
use super::{tools, McpServeOptions};
use crate::api::ExecutionContext;

use std::sync::Arc;
use tokio::sync::Semaphore;

pub(super) struct GraphServer {
    pub(super) options: McpServeOptions,
    pub(super) slots: Arc<Semaphore>,
}

mod server;

mod execution;
use execution::internal;
