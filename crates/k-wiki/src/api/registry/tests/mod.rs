use super::*;

#[test]
fn registry_is_sorted_unique_and_advertises_exact_mcp_surface() {
    let registry = operation_descriptors();
    let ids = registry.keys().copied().collect::<Vec<_>>();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
    assert_eq!(registry.len(), 20);

    let tools = mcp_operation_descriptors()
        .into_iter()
        .filter_map(|descriptor| descriptor.mcp_tool_name)
        .collect::<Vec<_>>();
    assert_eq!(
        tools,
        [
            "wiki_list_bundles",
            "wiki_list_directory",
            "wiki_get_concept",
            "wiki_search_concepts",
            "wiki_get_backlinks",
            "wiki_get_neighborhood",
            "wiki_get_diagnostics",
            "wiki_get_recent_changes",
            "wiki_memory_recall",
            "wiki_create_bundle",
            "wiki_create_page",
            "wiki_populate_page",
            "wiki_memory_record",
            "wiki_memory_transition",
            "wiki_validate",
            "wiki_check_links",
            "wiki_build",
        ]
    );
}
#[test]
fn memory_sources_require_kind_and_reference() {
    let descriptor = operation_descriptor("record_memory").unwrap();
    let schema = (descriptor.request_schema)();
    let sources = &schema["properties"]["sources"];
    assert_eq!(sources["minItems"], 1);
    assert_eq!(sources["items"]["required"], json!(["kind", "reference"]));
    assert_eq!(sources["items"]["additionalProperties"], false);
}
