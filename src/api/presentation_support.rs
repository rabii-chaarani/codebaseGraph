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

pub(crate) fn serialize_search_block(payload: &serde_json::Value) -> String {
    let results = value_array(payload, "results");
    let mut lines = vec![format!(
        "q {} layer={}",
        block_value(value_str(payload, "query")),
        block_value(value_str(payload, "layer"))
    )];
    let mut current_path: Option<String> = None;
    for result in results {
        let result_path = value_str(result, "path").to_string();
        if current_path.as_deref() != Some(result_path.as_str()) {
            if lines.len() > 1 {
                lines.push(String::new());
            }
            lines.push(format!("file path {}", block_value(&result_path)));
            current_path = Some(result_path);
        }
        let mut result_parts = vec![
            format!("- {}", value_str(result, "type")),
            block_value(value_str(result, "label")),
            block_span(result.get("span")),
        ];
        if let Some(rank_score) = result.get("rank_score").and_then(serde_json::Value::as_f64) {
            result_parts.push(format!("rank_score={rank_score:.2}"));
        }
        if let Some(id) = result.get("id").and_then(serde_json::Value::as_str) {
            result_parts.push(format!("id={}", block_value(id)));
        }
        let layer = value_str(result, "layer");
        if !layer.is_empty() {
            result_parts.push(format!("layer={}", block_value(layer)));
        }
        let summary = value_str(result, "summary");
        if !summary.is_empty() && summary != value_str(result, "label") {
            result_parts.push(format!("summary={}", block_value(summary)));
        }
        lines.push(result_parts.join(" "));
    }
    format!("{}\n", lines.join("\n"))
}

pub(crate) fn serialize_query_block(payload: &serde_json::Value) -> String {
    let rows = value_array(payload, "rows");
    let columns = query_columns(value_str(payload, "statement"));
    let mut lines = vec![format!(
        "query rows={} truncated={}",
        payload
            .get("row_count")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(rows.len() as u64),
        value_bool(payload, "truncated")
    )];
    lines.push(format!(
        "statement {}",
        block_value(value_str(payload, "statement"))
    ));
    if !columns.is_empty() {
        lines.push(format!("columns {}", columns.join(",")));
    }
    for (index, row) in rows.iter().enumerate() {
        let values = row
            .as_array()
            .cloned()
            .unwrap_or_else(|| vec![(*row).clone()]);
        let row_text = if !columns.is_empty() && columns.len() == values.len() {
            columns
                .iter()
                .zip(values.iter())
                .map(|(column, value)| format!("{column}={}", block_json_value(value)))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            values
                .iter()
                .map(block_json_value)
                .collect::<Vec<_>>()
                .join(" ")
        };
        lines.push(
            format!("row {} {}", index + 1, row_text)
                .trim_end()
                .to_string(),
        );
    }
    format!("{}\n", lines.join("\n"))
}

pub(crate) fn serialize_context_block(payload: &serde_json::Value) -> String {
    let mut lines = vec![format!(
        "context {} id={} layer={} profile={}",
        value_str(payload, "node_type"),
        block_value(value_str(payload, "node_id")),
        block_value(value_str(payload, "layer")),
        block_value(value_str(payload, "profile"))
    )];
    let mut current_path: Option<String> = None;
    for context in value_array(payload, "context") {
        let context_path = value_str(context, "path").to_string();
        if current_path.as_deref() != Some(context_path.as_str()) {
            if lines.len() > 1 {
                lines.push(String::new());
            }
            lines.push(format!("file path {}", block_value(&context_path)));
            current_path = Some(context_path);
        }
        let mut parts = vec![
            value_str(context, "direction").to_string(),
            value_str(context, "relation").to_string(),
            value_str(context, "type").to_string(),
            block_value(value_str(context, "label")),
            block_span(context.get("span")),
        ];
        let summary = value_str(context, "summary");
        if !summary.is_empty() && summary != value_str(context, "label") {
            parts.push(format!("summary={}", block_value(summary)));
        }
        if let Some(field_name) = context
            .get("field_name")
            .and_then(serde_json::Value::as_str)
        {
            parts.push(format!("field_name={}", block_value(field_name)));
        }
        if let Some(child_index) = context
            .get("child_index")
            .and_then(serde_json::Value::as_i64)
        {
            parts.push(format!("child_index={child_index}"));
        }
        lines.push(parts.join(" ").trim_end().to_string());
    }
    format!("{}\n", lines.join("\n"))
}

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
