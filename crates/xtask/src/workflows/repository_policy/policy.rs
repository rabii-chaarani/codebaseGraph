use super::*;
pub(super) fn valid(policy: &YamlValue) -> bool {
    let policy_run = yaml_path(policy, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let candidate_append = "true) args+=(--release-candidate) ;;";
    let ordinary_branch = "false) ;;";
    yaml_path(policy, &["name"]).and_then(YamlValue::as_str)
        == Some("Check repository release policy")
        && yaml_path(policy, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(policy, &["env", "TESTED_SHA"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(policy, &["env", "RELEASE_CANDIDATE"]).and_then(YamlValue::as_str)
            == Some("${{ steps.purpose.outputs.release-candidate }}")
        && policy.get("if").is_none()
        && policy.get("continue-on-error").is_none()
        && [
            "args=(release-gate --source-sha \"$TESTED_SHA\")",
            candidate_append,
            ordinary_branch,
            "Invalid repository-policy purpose",
            "cargo run -p xtask --locked -- \"${args[@]}\"",
        ]
        .iter()
        .all(|token| policy_run.contains(token))
        && !policy_run.contains("--allow-dirty")
}
