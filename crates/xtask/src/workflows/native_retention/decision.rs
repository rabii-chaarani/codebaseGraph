use super::*;
pub(super) fn valid(selector_step: &YamlValue) -> bool {
    yaml_path(selector_step, &["name"]).and_then(YamlValue::as_str)
        == Some("Select native artifact retention")
        && yaml_path(selector_step, &["id"]).and_then(YamlValue::as_str) == Some("decision")
        && yaml_path(selector_step, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(selector_step, &["run"])
            .and_then(YamlValue::as_str)
            .is_some_and(|run| !run.trim().is_empty())
        && selector_step.get("uses").is_none()
        && selector_step.get("env").is_none()
        && selector_step.get("if").is_none()
        && selector_step.get("continue-on-error").is_none()
}
