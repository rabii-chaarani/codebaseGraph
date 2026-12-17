use super::*;
pub(super) fn check(output: std::process::Output, expected_bundle: &Path) -> Value {
    if !output.status.success() {
        return failure(&output);
    }
    let responses = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .collect::<Vec<_>>();
    let initialize = response_for_id(&responses, 1);
    let tools_response = response_for_id(&responses, 2);
    let bundles_response = response_for_id(&responses, 3);
    let server_name_ok = initialize
        .and_then(|value| value.pointer("/result/serverInfo/name"))
        .and_then(serde_json::Value::as_str)
        == Some("Knowledge Wiki");
    let (tools_ok, list_schema_is_bound) = schema::check(tools_response);
    let bundle_ok = has_bundle(bundles_response, expected_bundle);
    report(
        expected_bundle,
        &output.stderr,
        server_name_ok,
        tools_ok,
        list_schema_is_bound,
        bundle_ok,
    )
}
fn has_bundle(bundles_response: Option<&Value>, expected_bundle: &Path) -> bool {
    let expected_bundle_id = expected_bundle
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("knowledge");
    let bundles = bundles_response
        .and_then(|value| value.pointer("/result/structuredContent/result"))
        .and_then(serde_json::Value::as_array);
    bundles.is_some_and(|bundles| {
        bundles.len() == 1
            && bundles[0].get("id").and_then(serde_json::Value::as_str) == Some(expected_bundle_id)
    })
}
fn report(
    expected_bundle: &Path,
    stderr: &[u8],
    server_name_ok: bool,
    tools_ok: bool,
    list_schema_is_bound: bool,
    bundle_ok: bool,
) -> Value {
    let ok = server_name_ok && tools_ok && list_schema_is_bound && bundle_ok;
    json!({
        "ok": ok,
        "checks": {
            "configuration": true,
            "mcp_startup": true,
            "schema": tools_ok && list_schema_is_bound,
            "bundle": bundle_ok,
            "registration": true,
            "server_name": server_name_ok,
            "required_tools": tools_ok,
            "single_bundle_schema": list_schema_is_bound,
            "configured_bundle": bundle_ok,
        },
        "bundle_root": expected_bundle.to_string_lossy(),
        "stderr": String::from_utf8_lossy(stderr),
    })
}

fn response_for_id(responses: &[serde_json::Value], id: u64) -> Option<&serde_json::Value> {
    responses
        .iter()
        .find(|response| response.get("id").and_then(serde_json::Value::as_u64) == Some(id))
}
fn failure(output: &std::process::Output) -> Value {
    json!({
        "ok": false,
        "error": "configured MCP command exited unsuccessfully",
        "returncode": output.status.code(),
        "stderr": String::from_utf8_lossy(&output.stderr),
    })
}
