use super::*;
pub(super) fn valid(classify: &YamlValue) -> bool {
    let identity = yaml_step_by_id(classify, "identity").unwrap_or(&YamlValue::Null);
    let identity_run = yaml_path(identity, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(identity, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
        == Some("${{ github.token }}")
        && yaml_path(identity, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && identity_run.contains(".user.id == 41898282")
        && identity_run.contains("autorelease: pending")
        && identity_run.contains("$main[0].object.sha")
}
