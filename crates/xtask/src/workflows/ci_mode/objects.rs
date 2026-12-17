use super::*;
pub(super) fn valid(classify: &YamlValue) -> bool {
    let git_objects = yaml_step_by_id(classify, "git-objects").unwrap_or(&YamlValue::Null);
    let objects_run = yaml_path(git_objects, &["with"]).unwrap_or(&YamlValue::Null);
    yaml_path(git_objects, &["if"]).and_then(YamlValue::as_str)
        == Some("steps.identity.outputs.candidate == 'true'")
        && yaml_path(git_objects, &["continue-on-error"]).and_then(YamlValue::as_bool) == Some(true)
        && yaml_path(objects_run, &["ref"]).and_then(YamlValue::as_str)
            == Some("${{ steps.identity.outputs.base_sha }}")
        && yaml_path(objects_run, &["path"]).and_then(YamlValue::as_str) == Some("git-objects")
        && yaml_path(objects_run, &["persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
}
