use super::*;
pub(super) fn file(
    lines: &mut Vec<String>,
    current_path: &mut Option<String>,
    result: &serde_json::Value,
) {
    let result_path = value_str(result, "path").to_string();
    if current_path.as_deref() != Some(result_path.as_str()) {
        if lines.len() > 1 {
            lines.push(String::new());
        }
        lines.push(format!("file path {}", block_value(&result_path)));
        *current_path = Some(result_path);
    }
}
