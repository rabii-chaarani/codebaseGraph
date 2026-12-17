use std::collections::BTreeSet;

pub(crate) const GRAPH_SCHEMA_JSON: &str = include_str!("../../assets/graph_schema.json");
pub(crate) const QUERY_HELPERS_JSON: &str = include_str!("../../assets/query_helpers.json");
pub(crate) const ARCHITECTURE_QUERIES_JSON: &str =
    include_str!("../../assets/architecture_queries.json");

pub(crate) fn metadata_payload(source: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(source)
        .map_err(|error| format!("failed to parse embedded metadata: {error}"))
}

pub(crate) fn filter_architecture_group(
    payload: &mut serde_json::Value,
    group: &str,
) -> Result<(), String> {
    let groups = payload
        .get("groups")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let selected: Vec<serde_json::Value> = groups
        .iter()
        .filter(|value| value.get("name").and_then(serde_json::Value::as_str) == Some(group))
        .cloned()
        .collect();
    if selected.is_empty() {
        let valid = groups
            .iter()
            .filter_map(|value| value.get("name").and_then(serde_json::Value::as_str))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "Unknown architecture query group: {group}. Valid groups: {valid}"
        ));
    }
    if let Some(object) = payload.as_object_mut() {
        object.insert("groups".to_string(), serde_json::Value::Array(selected));
    }
    Ok(())
}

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
    for relation in &relation_schemas {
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
    if include_fts {
        statements.extend(fts_index_statements(&node_tables));
    }
    statements
}

#[derive(Debug, Clone)]
struct RelationSchema {
    name: String,
    source_types: Vec<String>,
    target_types: Vec<String>,
}

#[path = "catalog_support/declared.rs"]
mod declared;
use declared::*;
#[path = "catalog_support/fallback.rs"]
mod fallback;
use fallback::*;
#[path = "catalog_support/fts.rs"]
mod fts;
use fts::*;
fn string_array(value: &serde_json::Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn node_table_sql(table: &str, fields: Vec<(&'static str, &'static str)>) -> String {
    let columns: Vec<String> = fields
        .into_iter()
        .map(|(name, value_type)| {
            let primary_key = if name == "id" { " PRIMARY KEY" } else { "" };
            format!("  `{name}` {value_type}{primary_key}")
        })
        .collect();
    format!(
        "CREATE NODE TABLE IF NOT EXISTS `{table}`(\n{}\n)",
        columns.join(",\n")
    )
}

fn relation_table_sql(
    table: &str,
    from_tables: &[String],
    to_tables: &[String],
    role: &str,
) -> String {
    let endpoints: Vec<String> = from_tables
        .iter()
        .flat_map(|from_table| {
            to_tables
                .iter()
                .map(move |to_table| format!("  FROM `{from_table}` TO `{to_table}`"))
        })
        .collect();
    let mut columns = endpoints;
    columns.push(format!("  `role` STRING DEFAULT '{role}'"));
    format!(
        "CREATE REL TABLE IF NOT EXISTS `{table}`(\n{}\n)",
        columns.join(",\n")
    )
}

fn node_fields(table: &str) -> Vec<(&'static str, &'static str)> {
    let mut fields = common_node_fields();
    if table == "File" {
        fields.push(("content_hash", "STRING"));
    }
    fields
}

fn common_node_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("id", "STRING"),
        ("label", "STRING"),
        ("kind", "STRING"),
        ("language", "STRING"),
        ("grammar_version", "STRING"),
        ("path", "STRING"),
        ("qualified_name", "STRING"),
        ("scope_id", "STRING"),
        ("line_start", "INT64"),
        ("line_end", "INT64"),
        ("byte_start", "INT64"),
        ("byte_end", "INT64"),
        ("tree_sitter_node_type", "STRING"),
        ("capture_name", "STRING"),
        ("summary", "STRING"),
        ("text", "STRING"),
        ("metadata", "JSON"),
    ]
}

fn edge_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("id", "STRING"),
        ("kind", "STRING"),
        ("source_id", "STRING"),
        ("target_id", "STRING"),
        ("confidence", "DOUBLE"),
        ("field_name", "STRING"),
        ("child_index", "INT64"),
        ("line_start", "INT64"),
        ("line_end", "INT64"),
        ("metadata", "JSON"),
    ]
}

pub(crate) fn value_array<'a>(
    payload: &'a serde_json::Value,
    key: &str,
) -> &'a [serde_json::Value] {
    payload
        .get(key)
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub(crate) fn value_str<'a>(payload: &'a serde_json::Value, key: &str) -> &'a str {
    payload
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
}

pub(crate) fn cypher_single_quoted(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

#[cfg(test)]
mod tests {
    use super::schema_statements_from_copy_statements;

    #[test]
    fn declared_schema_includes_ordered_syntax_relationship_columns() {
        let statements = schema_statements_from_copy_statements(
            false,
            &["COPY `SyntaxCapture` FROM \"/tmp/syntaxcapture.json\";".to_string()],
        );

        assert!(statements.iter().any(|statement| {
            statement.contains("CREATE NODE TABLE IF NOT EXISTS `SyntaxCapture`")
                && statement.contains("`grammar_version` STRING")
        }));
        assert!(statements.iter().any(|statement| {
            statement.contains("CREATE NODE TABLE IF NOT EXISTS `SyntaxChild`")
                && statement.contains("`field_name` STRING")
                && statement.contains("`child_index` INT64")
        }));
        assert!(statements.iter().any(|statement| {
            statement.contains("CREATE REL TABLE IF NOT EXISTS `FROM_SyntaxChild`")
                && statement.contains("FROM `SyntaxCapture` TO `SyntaxChild`")
        }));
        let fts = schema_statements_from_copy_statements(
            true,
            &["COPY `SyntaxCapture` FROM \"/tmp/syntaxcapture.json\";".to_string()],
        );
        assert!(fts.iter().any(|statement| {
            statement
                .contains("CREATE_FTS_INDEX('SyntaxCapture', 'idx_syntax_captures_SyntaxCapture'")
                && statement.contains("'tree_sitter_node_type'")
                && statement.contains("'text'")
        }));
    }
}

#[cfg(test)]
#[test]
fn incomplete_relations_do_not_add_tables() {
    let mut nodes = BTreeSet::new();
    let item = serde_json::json!({"name":"Edge","source_types":["File"]});
    assert!(declared::decode(&item, &mut nodes).is_none());
    assert!(nodes.is_empty());
}
