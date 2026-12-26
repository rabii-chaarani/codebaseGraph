use super::*;

pub(super) fn target(release: &YamlValue, issues: &mut Vec<String>) {
    let release_target =
        yaml_path(release, &["jobs", "release-target"]).unwrap_or(&YamlValue::Null);
    for marker in [
        "github.event_name == 'workflow_run'",
        "github.event.workflow_run.event == 'push'",
        "github.event.workflow_run.head_branch == 'main'",
        "github.event.workflow_run.conclusion == 'success'",
    ] {
        if !yaml_path(release_target, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-success-guard-missing: target must require {marker}."
            ));
        }
    }
}
pub(super) fn verified(release: &YamlValue, issues: &mut Vec<String>) {
    let release_target =
        yaml_path(release, &["jobs", "release-target"]).unwrap_or(&YamlValue::Null);
    let verified = yaml_step_by_id(release_target, "verified").unwrap_or(&YamlValue::Null);
    for (field, expected) in [
        (
            "ci-run-id",
            "${{ github.event.workflow_run.id || inputs.resume-ci-run }}",
        ),
        ("expected-sha", "${{ github.event.workflow_run.head_sha }}"),
        (
            "require-release",
            "${{ github.event_name == 'workflow_dispatch' }}",
        ),
    ] {
        if yaml_path(verified, &["with", field]).and_then(YamlValue::as_str) != Some(expected) {
            issues.push(format!(
                "FAIL: release-trigger-binding-missing: verified {field} must bind {expected}."
            ));
        }
    }
    if yaml_path(verified, &["uses"]).and_then(YamlValue::as_str)
        != Some("./.github/actions/verified-release")
    {
        issues.push(
            "FAIL: release-trigger-binding-missing: use the shared exact-release verifier.".into(),
        );
    }
}
pub(super) fn sha(release: &YamlValue, issues: &mut Vec<String>) {
    let release_target =
        yaml_path(release, &["jobs", "release-target"]).unwrap_or(&YamlValue::Null);
    let publisher =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    for job in [
        release_target,
        publisher,
        yaml_path(release, &["jobs", "ci-gate"]).unwrap_or(&YamlValue::Null),
    ] {
        if yaml_contains_string(job, "github.sha") {
            issues.push(
                "FAIL: release-github-sha-forbidden: source identity must come from verified CI."
                    .into(),
            );
        }
    }
}
