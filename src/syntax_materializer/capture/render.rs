use super::*;
pub(in crate::syntax_materializer) fn metadata_value_label(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(boolean) => Some(boolean.to_string()),
        Value::Array(items) => Some(format!(
            "[{}]",
            items
                .iter()
                .filter_map(metadata_value_label)
                .map(|item| format!("'{item}'"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Value::Object(object) => metadata_object_label(object),
        Value::Null => None,
    }
}
