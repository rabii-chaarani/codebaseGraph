use super::*;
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
        let row_text = row_text(&columns, row);
        lines.push(
            format!("row {} {}", index + 1, row_text)
                .trim_end()
                .to_string(),
        );
    }
    format!("{}\n", lines.join("\n"))
}
pub(super) fn row_text(columns: &[String], row: &serde_json::Value) -> String {
    let values = row
        .as_array()
        .cloned()
        .unwrap_or_else(|| vec![(*row).clone()]);
    if !columns.is_empty() && columns.len() == values.len() {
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
    }
}
