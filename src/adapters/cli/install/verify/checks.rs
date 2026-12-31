use super::*;
pub(in crate::adapters::cli) fn stdio_checks(
    responses: &[serde_json::Value],
) -> BTreeMap<String, bool> {
    let by_id = index(responses);
    let mut checks = BTreeMap::new();
    checks.insert("initialize".into(), initialized(by_id.get(&1).copied()));
    checks.insert("tools_list".into(), has_tools(by_id.get(&2).copied()));
    checks.insert(
        "graph_health".into(),
        flag(
            by_id.get(&3).copied(),
            "/result/structuredContent/graph_readable",
        ),
    );
    checks.insert(
        "graph_search".into(),
        by_id
            .get(&4)
            .is_some_and(|v| v["result"]["isError"] == false),
    );
    checks.insert(
        "tool_error_result".into(),
        flag(by_id.get(&5).copied(), "/result/isError"),
    );
    checks
}
fn initialized(response: Option<&serde_json::Value>) -> bool {
    response
        .and_then(|v| v.pointer("/result/protocolVersion"))
        .and_then(serde_json::Value::as_str)
        == Some(CodebaseGraphApi::latest_mcp_protocol_version())
}
fn flag(response: Option<&serde_json::Value>, path: &str) -> bool {
    response
        .and_then(|v| v.pointer(path))
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}
fn has_tools(response: Option<&serde_json::Value>) -> bool {
    let tools = response
        .and_then(|value| value.pointer("/result/tools"))
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let tool_names = tools
        .iter()
        .filter_map(|tool| tool.get("name").and_then(serde_json::Value::as_str))
        .collect::<BTreeSet<_>>();
    let expected = BTreeSet::from([
        "graph_health",
        "graph_search",
        "graph_calls",
        "graph_context",
        "graph_impact",
        "graph_query",
        "graph_references",
        "graph_resolve",
        "graph_schema",
        "graph_query_helpers",
        "graph_syntax",
    ]);
    tools.len() == expected.len() && tool_names == expected
}
fn index(responses: &[serde_json::Value]) -> BTreeMap<u64, &serde_json::Value> {
    let mut by_id = BTreeMap::new();
    for response in responses {
        if let Some(id) = response.get("id").and_then(serde_json::Value::as_u64) {
            by_id.insert(id, response);
        }
    }
    by_id
}

#[cfg(test)]
#[test]
fn syntax_is_required_once_in_the_installed_catalog() {
    let mut tools: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../../../tests/support/rmcp/tools.json")).unwrap();
    let valid = |items: &[serde_json::Value]| {
        has_tools(Some(&serde_json::json!({"result":{"tools":items}})))
    };
    assert!(valid(&tools));
    tools.retain(|tool| tool["name"] != "graph_syntax");
    assert!(!valid(&tools));
    tools.push(serde_json::json!({"name":"graph_change_impact"}));
    assert!(!valid(&tools));
    tools.pop();
    tools.push(tools[0].clone());
    assert!(!valid(&tools));
}
