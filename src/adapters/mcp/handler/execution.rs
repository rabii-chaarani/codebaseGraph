use super::*;
use rmcp::{
    model::{CallToolRequestParams, CallToolResponse},
    ErrorData,
};
impl GraphServer {
    pub(super) async fn execute(
        &self,
        request: CallToolRequestParams,
        execution: ExecutionContext,
    ) -> Result<CallToolResponse, ErrorData> {
        let slot = self.slots.clone().acquire_owned().await.map_err(internal)?;
        let options = self.options.clone();
        tokio::task::spawn_blocking(move || {
            // Keep admission charged until synchronous graph work actually exits.
            let _slot = slot;
            let arguments = serde_json::Value::Object(request.arguments.unwrap_or_default());
            let result = tools::mcp_call_tool_result_with_context(
                &request.name,
                &arguments,
                &options,
                execution,
            )
            .map_err(|message| ErrorData::invalid_params(message, None))?;
            serde_json::from_value(result)
                .map(CallToolResponse::Complete)
                .map_err(internal)
        })
        .await
        .map_err(internal)?
    }
}

pub(super) fn internal(error: impl std::fmt::Display) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}
