use super::*;
pub(super) fn declared_graph_schema() -> Option<(Vec<String>, Vec<RelationSchema>)> {
    let schema = metadata_payload(GRAPH_SCHEMA_JSON).ok()?;
    let mut node_tables = value_array(&schema, "node_types")
        .iter()
        .map(|node| value_str(node, "name").to_string())
        .filter(|name| !name.is_empty())
        .collect::<BTreeSet<_>>();
    let mut relation_schemas = value_array(&schema, "relation_types")
        .iter()
        .filter_map(|relation| decode(relation, &mut node_tables))
        .collect::<Vec<_>>();
    relation_schemas.sort_by(|left, right| left.name.cmp(&right.name));
    Some((node_tables.into_iter().collect(), relation_schemas))
}
pub(super) fn decode(
    relation: &serde_json::Value,
    node_tables: &mut BTreeSet<String>,
) -> Option<RelationSchema> {
    let name = value_str(relation, "name").to_string();
    if name.is_empty() {
        return None;
    }
    let source_types = string_array(relation, "source_types");
    let target_types = string_array(relation, "target_types");
    if source_types.is_empty() || target_types.is_empty() {
        return None;
    }
    node_tables.extend(source_types.iter().cloned());
    node_tables.extend(target_types.iter().cloned());
    Some(RelationSchema {
        name,
        source_types,
        target_types,
    })
}
