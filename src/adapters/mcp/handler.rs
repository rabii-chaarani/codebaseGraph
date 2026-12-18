use super::{tools, McpServeOptions};
use crate::api::ExecutionContext;
use rmcp::{model::*, service::RequestContext, ErrorData, RoleServer, ServerHandler};
use std::{sync::Arc, time::Duration};
use tokio::sync::Semaphore;

pub(super) struct GraphServer {
    pub(super) options: McpServeOptions,
    pub(super) slots: Arc<Semaphore>,
}

impl ServerHandler for GraphServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_server_info(
            Implementation::new("codebase_graph", env!("CARGO_PKG_VERSION")),
        )
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let catalog = tools::generate_mcp_specs().map_err(internal)?;
        serde_json::from_value(catalog).map_err(internal)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let timeout = Duration::from_secs(120);
        // Coordinator deadlines are reserved for hook health and search calls.
        let execution = ExecutionContext::default();
        tokio::select! {
            _ = context.ct.cancelled() => Err(internal("Request cancelled")),
            result = tokio::time::timeout(timeout, self.execute(request, execution)) =>
                result.map_err(|_| internal("Graph request timed out"))?,
        }
    }
}

mod execution;
use execution::internal;
