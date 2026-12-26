use super::*;
pub(super) fn valid(job: &YamlValue) -> bool {
    let expected_needs = BTreeSet::from(["release-target".to_string(), "ci-gate".to_string()]);
    let preflight_steps = yaml_path(job, &["steps"]).and_then(YamlValue::as_sequence);
    let job_condition = yaml_path(job, &["if"]).and_then(YamlValue::as_str);
    job_condition
        == Some("needs.release-target.outputs.should-publish == 'true' && needs.release-target.outputs.automatic == 'true'")
        && yaml_path(job, &["needs"]).and_then(yaml_string_set) == Some(expected_needs)
        && yaml_path(job, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && preflight_steps.is_some_and(|steps| steps.len() == 4)
        && yaml_mapping_key_set(yaml_path(job, &["permissions"]))
            == Some(BTreeSet::from(["contents".to_string()]))
        && yaml_path(job, &["permissions", "contents"]).and_then(YamlValue::as_str) == Some("read")
        && job.get("environment").is_none()
        && job.get("env").is_none()
        && job.get("continue-on-error").is_none()
}
