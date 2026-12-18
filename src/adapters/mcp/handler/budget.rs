use super::*;
use rmcp::{
    model::{CallToolRequestParams, CallToolResponse},
    ErrorData,
};
use rmcp::{service::RequestContext, RoleServer};
use std::time::Duration;
impl GraphServer {
    pub(super) async fn dispatch(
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
