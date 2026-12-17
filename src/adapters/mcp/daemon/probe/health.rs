use super::*;
use crate::mcp_client::call_mcp_tool;
use std::path::Path;
use std::time::Duration;
pub(super) fn graph_health(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    expected_repo_root: Option<&Path>,
) -> Result<serde_json::Value, String> {
    let graph_health_result = call_mcp_tool(
        endpoint,
        expected_fingerprint,
        expected_repo_root,
        "graph_health",
        json!({
            "include_structured_content": true,
            "output_format": "json",
        }),
        Duration::from_secs(15),
    )?;
    if graph_health_result
        .pointer("/structuredContent/graph_readable")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        return Err("HTTP graph_health reported an unreadable graph".to_string());
    }
    Ok(json!({"result":graph_health_result}))
}
