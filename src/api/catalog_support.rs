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

#[path = "catalog_support/columns.rs"]
mod columns;
use columns::*;
#[path = "catalog_support/sql.rs"]
mod sql;
use sql::*;
#[path = "catalog_support/schema.rs"]
mod schema;
pub(crate) use schema::schema_statements_from_copy_statements;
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
#[path = "catalog_support/tests/mod.rs"]
mod tests;
