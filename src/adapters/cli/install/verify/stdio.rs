use super::*;
pub(in crate::adapters::cli) fn verify_stdio(descriptor: &serde_json::Value) -> serde_json::Value {
    let Some(command) = descriptor_command(descriptor) else {
        return json!({"ok": false, "error": "install response did not contain a valid descriptor"});
    };
    let descriptor_name = descriptor
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let output = match process::run(&command, &payload(descriptor_name)) {
        Ok(output) => output,
        Err(error) => return json!({"ok": false, "command": command, "error": error.to_string()}),
    };
    summarize(&command, output)
}
fn summarize(command: &[String], output: std::process::Output) -> serde_json::Value {
    let responses = parse_stdio_json_lines(&output.stdout);
    if !output.status.success() {
        return json!({
            "ok": false,
            "command": command,
            "returncode": output.status.code().unwrap_or(1),
            "stderr": String::from_utf8_lossy(&output.stderr).to_string(),
            "responses": responses,
        });
    }
    let checks = stdio_checks(&responses);
    json!({
        "ok": checks.values().all(|value| *value),
        "command": command,
        "checks": checks,
        "responses": responses,
        "stderr": String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

pub(super) fn payload(descriptor_name: &str) -> String {
    [
        stdio_json_rpc_message(
            "initialize",
            json!({"protocolVersion": CodebaseGraphApi::latest_mcp_protocol_version(),
             "capabilities": {}, "clientInfo": {"name":"codebase-graph-verify","version":env!("CARGO_PKG_VERSION")}}),
            1,
        ),
        format!("{}\n",json!({"jsonrpc":"2.0","method":"notifications/initialized"})),
        stdio_json_rpc_message("tools/list", json!({}), 2),
        stdio_json_rpc_message(
            "tools/call",
            json!({"name": "graph_health", "arguments": {"include_structured_content": true}}),
            3,
        ),
        stdio_json_rpc_message(
            "tools/call",
            json!({"name": "graph_search", "arguments": {"query": descriptor_name, "limit": 1}}),
            4,
        ),
        stdio_json_rpc_message(
            "tools/call",
            json!({"name": "graph_query", "arguments": {"language":"rust","query":"(identifier)","limit":0}}),
            5,
        ),
    ]
    .join("")
}
pub(in crate::adapters::cli) fn stdio_json_rpc_message(
    method: &str,
    params: serde_json::Value,
    id: u64,
) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    }))
    .unwrap_or_else(|_| "{}".to_string())
        + "\n"
}

pub(in crate::adapters::cli) fn parse_stdio_json_lines(data: &[u8]) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(data)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .collect()
}
