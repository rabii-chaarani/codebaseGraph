use super::YamlValue;
pub(crate) fn yaml_path<'a>(value: &'a YamlValue, path: &[&str]) -> Option<&'a YamlValue> {
    let mut current = value;
    for key in path {
        current = current
            .as_mapping()?
            .get(YamlValue::String((*key).to_string()))?;
    }
    Some(current)
}
