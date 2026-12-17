use super::*;
pub(in crate::syntax_materializer) fn json_value_label(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(boolean) => Some(boolean.to_string()),
        Value::Object(object) => {
            for key in ["id", "name", "arg", "attr", "value"] {
                if let Some(value) = object.get(key) {
                    let label = json_value_label(value)?;
                    if !label.is_empty() {
                        return Some(label);
                    }
                }
            }
            None
        }
        _ => None,
    }
}
