use super::*;
pub(super) fn valid(required_step: &YamlValue) -> bool {
    let required_run = yaml_path(required_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(required_step, &["name"]).and_then(YamlValue::as_str)
        == Some("Require current mode and mandatory jobs")
        && yaml_path(required_step, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(required_step, &["env", "RESULTS"]).and_then(YamlValue::as_str)
            == Some("${{ toJSON(needs) }}")
        && yaml_path(required_step, &["env", "DECISION"]).and_then(YamlValue::as_str)
            == Some("${{ needs.classify.outputs.decision }}")
        && yaml_path(required_step, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && yaml_path(required_step, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && [
            "positive_metadata",
            "git/ref/heads/main",
            "pulls/$number",
            "RESULTS",
        ]
        .iter()
        .all(|key| required_run.contains(key))
        && !required_run.contains("echo success")
}
