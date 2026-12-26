use super::*;
pub(super) fn valid(classify: &YamlValue) -> bool {
    let trusted_base = yaml_step_by_id(classify, "trusted-base").unwrap_or(&YamlValue::Null);
    let trusted_run = yaml_path(trusted_base, &["with"]).unwrap_or(&YamlValue::Null);
    yaml_path(trusted_base, &["if"]).and_then(YamlValue::as_str)
        == Some("steps.identity.outputs.candidate == 'true'")
        && yaml_path(trusted_base, &["continue-on-error"]).and_then(YamlValue::as_bool)
            == Some(true)
        && yaml_path(trusted_run, &["ref"]).and_then(YamlValue::as_str)
            == Some("${{ steps.identity.outputs.base_sha }}")
        && yaml_path(trusted_run, &["path"]).and_then(YamlValue::as_str) == Some("trusted-base")
        && yaml_path(trusted_run, &["persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
}
