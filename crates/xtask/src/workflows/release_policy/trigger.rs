use super::*;
pub(super) fn check(release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(release, &["on", "push"]).is_some() {
        issues.push(
            "FAIL: release-direct-push-trigger: release must wait for the completed CI workflow."
                .to_string(),
        );
    }
    workflow_run(release, issues);
    if yaml_path(release, &["on", "workflow_dispatch"]).is_none() {
        issues.push(
            "FAIL: release-manual-trigger-missing: release must retain workflow_dispatch recovery."
                .to_string(),
        );
    }
    if yaml_path(release, &["concurrency", "group"]).and_then(YamlValue::as_str)
        != Some("release-main")
        || yaml_path(release, &["concurrency", "cancel-in-progress"]).and_then(YamlValue::as_bool)
            != Some(false)
        || yaml_path(release, &["concurrency", "queue"]).and_then(YamlValue::as_str) != Some("max")
    {
        issues.push(
            "FAIL: release-concurrency-invalid: automatic releases must serialize as release-main without cancellation."
                .to_string(),
        );
    }
}
fn workflow_run(release: &YamlValue, issues: &mut Vec<String>) {
    for (field, expected) in [
        ("workflows", BTreeSet::from(["CI".to_string()])),
        ("types", BTreeSet::from(["completed".to_string()])),
        ("branches", BTreeSet::from(["main".to_string()])),
    ] {
        let actual = yaml_path(release, &["on", "workflow_run", field])
            .and_then(yaml_string_set)
            .unwrap_or_default();
        if actual != expected {
            issues.push(format!(
                "FAIL: release-workflow-run-trigger: release workflow_run {field} is invalid."
            ));
        }
    }
}
