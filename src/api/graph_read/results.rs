use super::*;
pub(super) fn collect(
    rows: impl Iterator<Item = Vec<Value>>,
    limit: usize,
) -> (Vec<Vec<serde_json::Value>>, bool) {
    let mut result = Vec::new();
    for row in rows.take(limit + 1) {
        if result.len() == limit {
            return (result, true);
        }
        result.push(row.into_iter().map(json_safe_value).collect());
    }
    (result, false)
}
