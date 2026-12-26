use super::*;

pub(super) fn action(release: &YamlValue, issues: &mut Vec<String>) {
    let release_please =
        yaml_path(release, &["jobs", "release-please"]).unwrap_or(&YamlValue::Null);
    let action = yaml_step_by_id(release_please, "release").unwrap_or(&YamlValue::Null);
    if yaml_path(action, &["uses"]).and_then(YamlValue::as_str)
        != Some("googleapis/release-please-action@45996ed1f6d02564a971a2fa1b5860e934307cf7")
    {
        issues
            .push("FAIL: release-please-action-missing: retain the pinned proposal action.".into());
    }
    if yaml_path(action, &["with", "skip-github-release"]).and_then(YamlValue::as_bool)
        != Some(true)
    {
        issues.push(
            "FAIL: release-publication-gate-missing: release-please must never create tags.".into(),
        );
    }
}
pub(super) fn proposal(release: &YamlValue, issues: &mut Vec<String>) {
    let release_please =
        yaml_path(release, &["jobs", "release-please"]).unwrap_or(&YamlValue::Null);
    let proposal = yaml_step_by_id(release_please, "proposal").unwrap_or(&YamlValue::Null);
    for marker in [
        "main_sha",
        "actions/workflows/ci.yml/runs",
        "autorelease: pending",
        "::error::",
        "resume-ci-run",
    ] {
        if !yaml_contains_string(proposal, marker) {
            issues.push(format!(
                "FAIL: release-proposal-gate-missing: proposal preflight requires {marker}."
            ));
        }
    }
}
