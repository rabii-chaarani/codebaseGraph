use super::*;
pub(crate) fn serialize_schema_block(payload: &serde_json::Value) -> String {
    let node_types = value_array(payload, "node_types");
    let relation_types = value_array(payload, "relation_types");
    let search_indexes = value_array(payload, "search_indexes");
    let mut lines = vec![header(payload)];
    if !node_types.is_empty() {
        lines.push(format!("node_types {}", csv_names(node_types)));
    }
    if !relation_types.is_empty() {
        lines.push(format!("relation_types {}", csv_names(relation_types)));
    }
    for index in search_indexes {
        lines.push(format!(
            "index {} layer={} node_types={} fields={}",
            block_value(value_str(index, "name")),
            block_value(value_str(index, "layer")),
            csv_values(index.get("node_types")),
            csv_values(index.get("fields"))
        ));
    }
    profiles(payload, &mut lines);
    format!("{}\n", lines.join("\n"))
}
fn header(payload: &serde_json::Value) -> String {
    let node_types = value_array(payload, "node_types");
    let relation_types = value_array(payload, "relation_types");
    let parser_mappings = value_array(payload, "parser_node_mappings");
    let search_indexes = value_array(payload, "search_indexes");
    let profiles = payload
        .get("context_profiles")
        .and_then(serde_json::Value::as_object)
        .map(serde_json::Map::len)
        .unwrap_or_default();
    let query_helpers = value_array(payload, "query_helpers");
    format!(
        "schema {} version={} nodes={} relations={} parser_mappings={} indexes={} profiles={} helpers={}",
        block_value(value_str(payload, "ontology")),
        block_value(value_str(payload, "version")),
        node_types.len(),
        relation_types.len(),
        parser_mappings.len(),
        search_indexes.len(),
        profiles,
        query_helpers.len()
    )
}
fn profiles(payload: &serde_json::Value, lines: &mut Vec<String>) {
    if let Some(context_profiles) = payload
        .get("context_profiles")
        .and_then(serde_json::Value::as_object)
    {
        for (name, profile) in context_profiles {
            let relations = csv_values(profile.get("relations"));
            if relations.is_empty() {
                lines.push(format!("profile {}", block_value(name)));
            } else {
                lines.push(format!(
                    "profile {} relations={relations}",
                    block_value(name)
                ));
            }
        }
    }
}
