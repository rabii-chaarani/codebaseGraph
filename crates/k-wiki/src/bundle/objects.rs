use super::*;
pub(super) fn object(
    source_path: &str,
    line: Option<usize>,
    values: &yaml_serde::Mapping,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<JsonValue> {
    let mut object = serde_json::Map::with_capacity(values.len());
    for (key, value) in values {
        let Some(key) = key.as_str() else {
            diagnostics.push(Diagnostic::error(
                "invalid_frontmatter",
                source_path,
                line,
                "extension mappings must use string keys",
            ));
            return None;
        };
        object.insert(
            key.to_owned(),
            yaml_value_to_json(source_path, line, value, diagnostics)?,
        );
    }
    Some(JsonValue::Object(object))
}
