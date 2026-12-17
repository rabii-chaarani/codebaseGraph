use super::*;
pub(crate) fn schema_statements_from_copy_statements(
    include_fts: bool,
    copy_statements: &[String],
) -> Vec<String> {
    let tables = copy_tables(copy_statements);
    let (mut node_tables, relation_schemas) =
        declared_graph_schema().unwrap_or_else(|| dynamic_graph_schema_from_copy_tables(&tables));
    node_tables.sort();

    let mut statements = vec!["INSTALL json".to_string(), "LOAD json".to_string()];
    if include_fts {
        statements.extend(["INSTALL fts".to_string(), "LOAD fts".to_string()]);
    }
    statements.extend(
        node_tables
            .iter()
            .map(|table| node_table_sql(table, node_fields(table))),
    );
    statements.extend(
        relation_schemas
            .iter()
            .map(|relation| node_table_sql(&relation.name, edge_fields())),
    );
    append_relations(&mut statements, &relation_schemas);
    if include_fts {
        statements.extend(fts_index_statements(&node_tables));
    }
    statements
}
fn append_relations(statements: &mut Vec<String>, relation_schemas: &[RelationSchema]) {
    for relation in relation_schemas {
        statements.push(relation_table_sql(
            &format!("FROM_{}", relation.name),
            &relation.source_types,
            std::slice::from_ref(&relation.name),
            "source",
        ));
        statements.push(relation_table_sql(
            &format!("TO_{}", relation.name),
            std::slice::from_ref(&relation.name),
            &relation.target_types,
            "target",
        ));
    }
}
