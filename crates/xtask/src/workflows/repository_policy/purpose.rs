use super::*;
pub(super) fn valid(purpose: &YamlValue) -> bool {
    let purpose_run = yaml_path(purpose, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(purpose, &["name"]).and_then(YamlValue::as_str) == Some("Read current policy purpose")
        && yaml_path(purpose, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(purpose, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && yaml_path(purpose, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && purpose.get("if").is_none()
        && purpose.get("continue-on-error").is_none()
        && script(purpose_run)
}
fn script(purpose_run: &str) -> bool {
    [
        "set -euo pipefail",
        "GITHUB_EVENT_NAME",
        "GITHUB_REPOSITORY",
        "GITHUB_SHA",
        "GITHUB_REF",
        "REPOSITORY_ID",
        "gh api \"repos/$GITHUB_REPOSITORY/pulls/$number\"",
        "($event[0].pull_request | identity)",
        ".state == \"open\"",
        ".head.ref == \"release-please--branches--main--components--codebase-graph\"",
        ".head.repo.full_name == $repository",
        ".head.repo.id == $event[0].pull_request.head.repo.id",
        ".base.sha == $event[0].pull_request.base.sha",
        ".head.sha == $event[0].pull_request.head.sha",
        "Unsupported repository-policy event",
        "release-candidate=%s",
    ]
    .iter()
    .all(|token| purpose_run.contains(token))
        && !purpose_run.contains("|| candidate=false")
        && !purpose_run.contains("cargo run")
}
