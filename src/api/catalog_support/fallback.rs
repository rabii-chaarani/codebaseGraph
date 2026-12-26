use super::*;
pub(super) fn dynamic_graph_schema_from_copy_tables(
    tables: &BTreeSet<String>,
) -> (Vec<String>, Vec<RelationSchema>) {
    let relation_names = relation_names(tables);
    let node_tables = tables
        .iter()
        .filter(|table| {
            !table.starts_with("FROM_")
                && !table.starts_with("TO_")
                && !relation_names.contains(*table)
        })
        .cloned()
        .collect::<Vec<_>>();
    let relation_schemas = relation_names
        .into_iter()
        .map(|name| RelationSchema {
            name,
            source_types: node_tables.clone(),
            target_types: node_tables.clone(),
        })
        .collect();
    (node_tables, relation_schemas)
}
pub(super) fn copy_tables(copy_statements: &[String]) -> BTreeSet<String> {
    copy_statements
        .iter()
        .filter_map(|statement| {
            let start = statement.find('`')?;
            let rest = &statement[start + 1..];
            let end = rest.find('`')?;
            Some(rest[..end].to_string())
        })
        .collect()
}
fn relation_names(tables: &BTreeSet<String>) -> BTreeSet<String> {
    let mut relations = BTreeSet::new();
    for table in tables {
        if let Some(name) = table.strip_prefix("FROM_") {
            relations.insert(name.to_string());
        }
        if let Some(name) = table.strip_prefix("TO_") {
            relations.insert(name.to_string());
        }
    }
    relations
}
