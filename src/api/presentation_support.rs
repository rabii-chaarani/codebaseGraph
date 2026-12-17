#[path = "presentation_support/schema.rs"]
mod schema;
pub(crate) use schema::*;
#[path = "presentation_support/helpers.rs"]
mod helpers;
pub(crate) use helpers::*;
#[path = "presentation_support/syntax.rs"]
mod syntax;
pub(crate) use syntax::*;

#[path = "presentation_support/health.rs"]
mod health;
pub(crate) use health::*;
#[path = "presentation_support/maintenance.rs"]
mod maintenance;
use maintenance::*;
#[path = "presentation_support/buckets.rs"]
mod buckets;
use buckets::*;
#[path = "presentation_support/refresh.rs"]
mod refresh;
use refresh::*;
#[path = "presentation_support/scalars.rs"]
mod scalars;
use scalars::*;

#[path = "presentation_support/paths.rs"]
mod paths;
use paths::*;
#[path = "presentation_support/search.rs"]
mod search;
pub(crate) use search::*;
#[path = "presentation_support/query.rs"]
mod query;
pub(crate) use query::*;
#[path = "presentation_support/context.rs"]
mod context;
pub(crate) use context::*;

pub(crate) fn serialize_plan_block(payload: &serde_json::Value) -> String {
    let mut lines = vec![format!(
        "plan mode={} scanned={} rebuild={} delete={} skip={} ignored={}",
        block_value(value_str(payload, "mode")),
        payload
            .get("scanned")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        payload
            .get("rebuilt")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        payload
            .get("deleted")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        payload
            .get("skipped")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        payload
            .get("ignored")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
    )];
    append_plan_path_lines(&mut lines, "rebuild", value_array(payload, "would_rebuild"));
    append_plan_path_lines(&mut lines, "delete", value_array(payload, "would_delete"));
    append_plan_path_lines(&mut lines, "skip", value_array(payload, "would_skip"));
    append_plan_path_lines(&mut lines, "ignore", value_array(payload, "ignored_paths"));
    format!("{}\n", lines.join("\n"))
}

pub(crate) fn serialize_uninstall_block(output: &serde_json::Value) -> String {
    let mut lines = vec![format!(
        "uninstall ok={} server_name={}",
        output["ok"].as_bool().unwrap_or(false),
        output["server_name"].as_str().unwrap_or_default()
    )];
    if let Some(state) = output["state"].as_object() {
        lines.push(format!(
            "state action={} path={}",
            state
                .get("action")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown"),
            state
                .get("path")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
        ));
    }
    for item in output["instructions"].as_array().into_iter().flatten() {
        lines.push(format!(
            "instructions action={} path={}",
            item["action"].as_str().unwrap_or("unknown"),
            item["path"].as_str().unwrap_or_default()
        ));
    }
    for item in output["mcp_clients"].as_array().into_iter().flatten() {
        lines.push(format!(
            "mcp client={} action={} path={}",
            item["client"].as_str().unwrap_or("unknown"),
            item["action"].as_str().unwrap_or("unknown"),
            item["path"].as_str().unwrap_or_default()
        ));
    }
    lines.join("\n") + "\n"
}

fn block_span(value: Option<&serde_json::Value>) -> String {
    let Some(span) = value.and_then(serde_json::Value::as_object) else {
        return String::new();
    };
    let start = span
        .get("line_start")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();
    let end = span
        .get("line_end")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(start);
    if start <= 0 && end <= 0 {
        String::new()
    } else {
        format!("L{start}-L{end}")
    }
}

fn append_query_spec_lines(lines: &mut Vec<String>, query: &serde_json::Value, indent: &str) {
    lines.push(format!(
        "{indent}query {} description={}",
        block_value(value_str(query, "name")),
        block_value(value_str(query, "description"))
    ));
    let parameters = csv_values(query.get("parameters"));
    if !parameters.is_empty() {
        lines.push(format!("{indent}parameters {parameters}"));
    }
    let returns = csv_values(query.get("returns"));
    if !returns.is_empty() {
        lines.push(format!("{indent}returns {returns}"));
    }
    if let Some(statement) = query
        .get("statement")
        .or_else(|| query.get("query"))
        .and_then(serde_json::Value::as_str)
    {
        lines.push(format!("{indent}statement {}", block_value(statement)));
    }
}

fn query_columns(statement: &str) -> Vec<String> {
    let upper = statement.to_ascii_uppercase();
    let Some(return_index) = upper.find("RETURN") else {
        return Vec::new();
    };
    let after_return = return_index + "RETURN".len();
    let end = ["ORDER BY", "LIMIT"]
        .iter()
        .filter_map(|marker| {
            upper[after_return..]
                .find(marker)
                .map(|index| after_return + index)
        })
        .min()
        .unwrap_or(statement.len());
    split_return_expressions(&statement[after_return..end])
        .into_iter()
        .filter_map(|expression| query_column_label(&expression))
        .collect()
}

fn split_return_expressions(text: &str) -> Vec<String> {
    let mut expressions = Vec::new();
    let mut current = String::new();
    let mut depth = 0_i32;
    for character in text.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth = (depth - 1).max(0);
                current.push(character);
            }
            ',' if depth == 0 => {
                let trimmed = current.trim();
                if !trimmed.is_empty() {
                    expressions.push(trimmed.to_string());
                }
                current.clear();
            }
            _ => current.push(character),
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        expressions.push(trimmed.to_string());
    }
    expressions
}

fn query_column_label(expression: &str) -> Option<String> {
    let parts = expression.split_whitespace().collect::<Vec<_>>();
    for index in 0..parts.len().saturating_sub(1) {
        if parts[index].eq_ignore_ascii_case("AS") && is_identifier(parts[index + 1]) {
            return Some(parts[index + 1].to_string());
        }
    }
    let label = expression.rsplit('.').next()?.trim();
    if is_identifier(label) {
        Some(label.to_string())
    } else {
        None
    }
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && chars.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

fn block_json_value(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(value) => value.to_string(),
        serde_json::Value::Number(value) => value.to_string(),
        serde_json::Value::String(value) => block_value(value),
        other => serde_json::to_string(other).unwrap_or_else(|_| "{}".to_string()),
    }
}

fn value_array<'a>(payload: &'a serde_json::Value, key: &str) -> &'a [serde_json::Value] {
    payload
        .get(key)
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn value_str<'a>(payload: &'a serde_json::Value, key: &str) -> &'a str {
    payload
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
}

fn value_bool(payload: &serde_json::Value, key: &str) -> bool {
    payload
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn csv_names(values: &[serde_json::Value]) -> String {
    values
        .iter()
        .filter_map(|value| value.get("name").and_then(serde_json::Value::as_str))
        .map(block_value)
        .collect::<Vec<_>>()
        .join(",")
}

fn csv_values(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(block_value)
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default()
}

fn append_plan_path_lines(lines: &mut Vec<String>, label: &str, paths: &[serde_json::Value]) {
    for path in paths {
        if let Some(path) = path.as_str() {
            lines.push(format!("{label} {}", block_value(path)));
        }
    }
}

fn block_value(value: &str) -> String {
    if value.is_empty() {
        "\"\"".to_string()
    } else if value.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.' | '/' | ':')
    }) {
        value.to_string()
    } else {
        serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
    }
}

#[cfg(test)]
#[test]
fn syntax_block_lists_fields() {
    let node = serde_json::json!({"type":"method","fields":{"body":{}}});
    assert_eq!(syntax::describe(&node), "node method fields=body");
}

#[cfg(test)]
#[test]
fn health_counts_default_only_for_invalid_values() {
    let data = serde_json::json!({"a":42,"b":-1});
    assert_eq!(health::count(&data, "a"), 42);
    assert_eq!(health::count(&data, "b"), 0);
}

#[cfg(test)]
#[test]
fn query_row_uses_names_only_when_lengths_match() {
    let row = serde_json::json!([2]);
    assert_eq!(query::row_text(&["n".into()], &row), "n=2");
    assert_eq!(query::row_text(&[], &row), "2");
}
