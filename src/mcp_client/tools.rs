use super::*;
impl McpLoopbackSession {
    pub(crate) fn call_tool(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
    ) -> Result<Value, String> {
        self.call_tool_inner(tool_name, arguments, expected_repo_root, timeout, None)
    }

    #[cfg(test)]
    pub(crate) fn call_tool_with_deadline(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
        deadline: Instant,
    ) -> Result<Value, String> {
        if !matches!(tool_name, "graph_health" | "graph_search") {
            return Err(
                "hook deadlines are only supported for graph_health and graph_search".to_string(),
            );
        }
        self.call_tool_inner(
            tool_name,
            arguments,
            expected_repo_root,
            timeout,
            Some(deadline),
        )
    }

    fn call_tool_inner(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
        hook_deadline: Option<Instant>,
    ) -> Result<Value, String> {
        let response = self.request(tool_name, arguments, timeout, hook_deadline)?;
        let result = result::decode(response)?;
        if let Some(expected_root) = expected_repo_root.filter(|_| tool_name == "graph_health") {
            repository::verify(&result, expected_root)?;
        }
        Ok(result)
    }
    fn request(
        &self,
        tool_name: &str,
        arguments: Value,
        timeout: Duration,
        hook_deadline: Option<Instant>,
    ) -> Result<McpHttpResponse, String> {
        loopback_http_json_request_with_hook_deadline(
            &self.endpoint,
            "POST",
            "/mcp",
            &[
                ("mcp-session-id", self.session_id.as_str()),
                (
                    "mcp-protocol-version",
                    crate::api::CodebaseGraphApi::latest_mcp_protocol_version(),
                ),
            ],
            Some(&json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": tool_name, "arguments": arguments}
            })),
            timeout,
            hook_deadline,
        )
    }
}
