use super::*;
pub(crate) fn yaml_string_set(value: &YamlValue) -> Option<BTreeSet<String>> {
    value.as_sequence().map(|items| {
        items
            .iter()
            .filter_map(YamlValue::as_str)
            .map(str::to_string)
            .collect()
    })
}

pub(crate) fn yaml_matches_string_set(
    value: Option<&YamlValue>,
    expected: &BTreeSet<String>,
) -> bool {
    value.and_then(YamlValue::as_sequence).is_some_and(|items| {
        items.len() == expected.len()
            && items.iter().all(YamlValue::is_string)
            && yaml_string_set(value.unwrap()) == Some(expected.clone())
    })
}

pub(crate) fn yaml_mapping_key_set(value: Option<&YamlValue>) -> Option<BTreeSet<String>> {
    value?
        .as_mapping()?
        .keys()
        .map(|key| key.as_str().map(str::to_string))
        .collect()
}
