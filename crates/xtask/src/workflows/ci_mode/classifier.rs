use super::*;
pub(super) fn valid(classify: &YamlValue) -> bool {
    let classify_outputs = yaml_path(classify, &["outputs"]).unwrap_or(&YamlValue::Null);
    let classify_perms = yaml_path(classify, &["permissions"]).unwrap_or(&YamlValue::Null);
    let expected_classify_outputs = BTreeSet::from(["mode".to_string(), "decision".to_string()]);
    yaml_path(classify, &["name"]).and_then(YamlValue::as_str) == Some("classify CI mode")
        && yaml_path(classify_perms, &["contents"]).and_then(YamlValue::as_str) == Some("read")
        && yaml_path(classify_perms, &["pull-requests"]).and_then(YamlValue::as_str) == Some("read")
        && yaml_mapping_key_set(Some(classify_outputs)) == Some(expected_classify_outputs)
        && yaml_path(classify_outputs, &["mode"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.mode }}")
        && yaml_path(classify_outputs, &["decision"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.decision }}")
        && identity::valid(classify)
        && trusted::valid(classify)
        && objects::valid(classify)
        && decision::valid(classify)
}
