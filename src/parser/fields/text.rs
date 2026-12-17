use super::*;
pub(in crate::parser) fn node_text(node: Node<'_>, source_bytes: &[u8]) -> Option<String> {
    node.utf8_text(source_bytes)
        .ok()
        .map(str::to_string)
        .filter(|value| !value.is_empty())
}

pub(in crate::parser) fn first_field_label(fields: &BTreeMap<String, Value>) -> String {
    for key in ["name", "id", "module", "path", "function"] {
        let Some(value) = fields.get(key).and_then(Value::as_str) else {
            continue;
        };
        if !value.is_empty() {
            return value.to_string();
        }
    }
    String::new()
}

pub(super) fn strip_import_delimiters(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_matches('<')
        .trim_matches('>')
        .trim()
        .to_string()
}

pub(super) fn strip_literal_delimiters(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

pub(super) fn clean_label(value: &str) -> String {
    value.trim().replace('\n', " ")
}
