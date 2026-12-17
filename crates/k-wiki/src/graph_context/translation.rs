use super::*;
pub(super) fn results(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    items(payload.get("results"), limit)
}
pub(super) fn context(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    items(
        payload.get("results").or_else(|| payload.get("context")),
        limit,
    )
}
fn items(values: Option<&Value>, limit: usize) -> Vec<GraphContextItem> {
    values
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(limit)
        .filter_map(translate_item)
        .collect()
}
fn translate_item(value: &Value) -> Option<GraphContextItem> {
    let id = value.get("id")?.as_str()?.to_string();
    let kind = value
        .get("type")
        .or_else(|| value.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let label = value.get("label")?.as_str()?.to_string();
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .filter(|path| paths::is_safe_relative_path(path))
        .map(ToOwned::to_owned);
    let summary = value
        .get("summary")
        .and_then(Value::as_str)
        .map(|text| truncate(text, MAX_SUMMARY_CHARS));
    Some(GraphContextItem {
        id,
        kind,
        label,
        path,
        summary,
    })
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut output = text.chars().take(max_chars).collect::<String>();
    if text.chars().count() > max_chars {
        output.push('…');
    }
    output
}
