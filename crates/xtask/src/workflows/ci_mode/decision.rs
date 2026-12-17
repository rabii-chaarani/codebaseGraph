use super::*;
pub(super) fn valid(classify: &YamlValue) -> bool {
    let decision = yaml_step_by_id(classify, "decision").unwrap_or(&YamlValue::Null);
    let decision_run = yaml_path(decision, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(decision, &["env", "CANDIDATE"]).and_then(YamlValue::as_str)
        == Some("${{ steps.identity.outputs.candidate }}")
        && yaml_path(decision, &["env", "TRUSTED_BASE_OUTCOME"]).and_then(YamlValue::as_str)
            == Some("${{ steps.trusted-base.outcome }}")
        && yaml_path(decision, &["env", "OBJECT_STORE_OUTCOME"]).and_then(YamlValue::as_str)
            == Some("${{ steps.git-objects.outcome }}")
        && [
            "trusted-base/crates/xtask/src/ci.rs",
            "git-objects",
            "cargo run -p xtask --locked --",
            "ci-mode --repo",
            "classifier-invalid-output",
            "positive_metadata",
        ]
        .iter()
        .all(|token| decision_run.contains(token))
}
