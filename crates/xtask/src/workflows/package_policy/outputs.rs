use super::*;
pub(super) fn valid(job: &YamlValue) -> bool {
    let expected_outputs = BTreeSet::from([
        "artifact-name".to_string(),
        "run-id".to_string(),
        "run-attempt".to_string(),
    ]);
    let preflight_outputs = yaml_path(job, &["outputs"]).unwrap_or(&YamlValue::Null);
    yaml_mapping_key_set(Some(preflight_outputs)) == Some(expected_outputs)
        && yaml_path(preflight_outputs, &["artifact-name"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.artifact-name }}")
        && yaml_path(preflight_outputs, &["run-id"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.run-id }}")
        && yaml_path(preflight_outputs, &["run-attempt"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.run-attempt }}")
}
