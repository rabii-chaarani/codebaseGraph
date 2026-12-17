use super::*;

pub(super) fn gate(release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(release, &["jobs", "ci-gate", "permissions", "actions"])
        .and_then(YamlValue::as_str)
        != Some("read")
        || yaml_path(release, &["jobs", "ci-gate", "outputs", "ci-run-id"]).is_none()
    {
        issues.push(
            "FAIL: release-exact-sha-gate-missing: release must resolve an exact-SHA CI run with actions: read."
                .to_string(),
        );
    }
    let ci_gate = yaml_path(release, &["jobs", "ci-gate"]).unwrap_or(&YamlValue::Null);
    let ci_gate_step = yaml_step_by_id(ci_gate, "wait").unwrap_or(&YamlValue::Null);
    for (field, expected) in [
        ("AUTOMATIC", "${{ needs.release-target.outputs.automatic }}"),
        (
            "REQUESTED_CI_RUN_ID",
            "${{ needs.release-target.outputs.ci-run-id }}",
        ),
    ] {
        if yaml_path(ci_gate_step, &["env", field]).and_then(YamlValue::as_str) != Some(expected) {
            issues.push(format!(
                "FAIL: release-trigger-run-validation-missing: CI gate {field} must bind {expected}."
            ));
        }
    }
}
pub(super) fn automatic(release: &YamlValue, issues: &mut Vec<String>) {
    let ci_gate = yaml_path(release, &["jobs", "ci-gate"]).unwrap_or(&YamlValue::Null);
    let ci_gate_step = yaml_step_by_id(ci_gate, "wait").unwrap_or(&YamlValue::Null);
    for marker in [
        "if [[ \"$AUTOMATIC\" == 'true' ]]",
        "actions/runs/$REQUESTED_CI_RUN_ID",
        ".github/workflows/ci.yml",
        ".event == \"push\"",
        ".head_branch == \"main\"",
        ".status == \"completed\"",
        ".conclusion == \"success\"",
    ] {
        if !yaml_path(ci_gate_step, &["run"]).is_some_and(|run| yaml_contains_string(run, marker)) {
            issues.push(format!(
                "FAIL: release-trigger-run-validation-missing: exact triggering CI validation must contain {marker}."
            ));
        }
    }
}
