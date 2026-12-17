use super::*;
pub(super) fn valid(ci: &YamlValue) -> bool {
    let native_job = yaml_path(ci, &["jobs", "native"]).unwrap_or(&YamlValue::Null);
    yaml_path(native_job, &["uses"]).and_then(YamlValue::as_str)
        == Some("./.github/workflows/native.yml")
        && yaml_path(native_job, &["needs"]).and_then(yaml_string_set)
            == Some(BTreeSet::from([
                "classify".to_string(),
                "native_retention".to_string(),
            ]))
        && matrix::valid(native_job)
        && yaml_path(native_job, &["if"]).and_then(YamlValue::as_str)
            == Some("needs.classify.outputs.mode == 'full'")
        && native_job.get("continue-on-error").is_none()
        && arguments::valid(native_job)
}
