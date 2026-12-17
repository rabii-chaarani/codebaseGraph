use super::*;
pub(crate) fn yaml_contains_string(value: &YamlValue, needle: &str) -> bool {
    match value {
        YamlValue::String(text) => text.contains(needle),
        YamlValue::Sequence(items) => items.iter().any(|item| yaml_contains_string(item, needle)),
        YamlValue::Mapping(mapping) => mapping.iter().any(|(key, value)| {
            yaml_contains_string(key, needle) || yaml_contains_string(value, needle)
        }),
        YamlValue::Tagged(tagged) => yaml_contains_string(&tagged.value, needle),
        _ => false,
    }
}
