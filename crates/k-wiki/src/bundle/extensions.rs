use super::*;
pub(super) fn yaml_value_to_json(
    source_path: &str,
    line: Option<usize>,
    value: &YamlValue,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<JsonValue> {
    match value {
        YamlValue::Null => Some(JsonValue::Null),
        YamlValue::Bool(value) => Some(JsonValue::Bool(*value)),
        YamlValue::Number(value) => serde_json::to_value(value).ok(),
        YamlValue::String(value) => Some(JsonValue::String(value.clone())),
        YamlValue::Sequence(values) => values
            .iter()
            .map(|v| yaml_value_to_json(source_path, line, v, diagnostics))
            .collect::<Option<Vec<_>>>()
            .map(JsonValue::Array),
        YamlValue::Mapping(values) => object(source_path, line, values, diagnostics),
        YamlValue::Tagged(_) => {
            diagnostics.push(Diagnostic::error(
                "invalid_frontmatter",
                source_path,
                line,
                "frontmatter YAML tags are not supported",
            ));
            None
        }
    }
}
