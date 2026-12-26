use super::*;
pub(super) fn job_valid(job: &YamlValue) -> bool {
    let steps = yaml_path(job, &["steps"]).and_then(YamlValue::as_sequence);
    let permissions = BTreeSet::from(["contents".to_string(), "pull-requests".to_string()]);
    yaml_path(job, &["name"]).and_then(YamlValue::as_str) == Some("repository policy")
        && yaml_path(job, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && yaml_mapping_key_set(yaml_path(job, &["permissions"])) == Some(permissions)
        && yaml_path(job, &["permissions", "contents"]).and_then(YamlValue::as_str) == Some("read")
        && yaml_path(job, &["permissions", "pull-requests"]).and_then(YamlValue::as_str)
            == Some("read")
        && ["if", "continue-on-error", "environment", "env"]
            .iter()
            .all(|key| job.get(*key).is_none())
        && steps.is_some_and(|steps| steps.len() == 4)
}
