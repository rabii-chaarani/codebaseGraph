use super::*;
pub(super) fn check(tools_response: Option<&Value>) -> (bool, bool) {
    let tools = tools_response
        .and_then(|value| value.pointer("/result/tools"))
        .and_then(serde_json::Value::as_array);
    let required_tools = [
        "wiki_list_bundles",
        "wiki_search_concepts",
        "wiki_get_concept",
        "wiki_memory_recall",
        "wiki_memory_record",
        "wiki_memory_transition",
        "wiki_populate_page",
        "wiki_validate",
        "wiki_check_links",
        "wiki_build",
    ];
    let tools_ok = tools.is_some_and(|tools| {
        required_tools.iter().all(|required| {
            tools
                .iter()
                .any(|tool| tool.get("name").and_then(serde_json::Value::as_str) == Some(required))
        })
    });
    (tools_ok, bound(tools))
}
fn bound(tools: Option<&Vec<Value>>) -> bool {
    tools
        .and_then(|tools| {
            tools.iter().find(|tool| {
                tool.get("name").and_then(serde_json::Value::as_str) == Some("wiki_list_bundles")
            })
        })
        .and_then(|tool| tool.pointer("/inputSchema/properties"))
        .and_then(serde_json::Value::as_object)
        .is_some_and(|properties| !properties.contains_key("repository_roots"))
}
