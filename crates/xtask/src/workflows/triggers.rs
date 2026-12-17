use super::*;
pub(super) fn check(ci: &YamlValue, issues: &mut Vec<String>) {
    let pull_request_bases = BTreeSet::from([
        "main",
        "cod103-stack/cod-105",
        "cod103-stack/cod-106",
        "cod103-stack/cod-56",
        "cod103-stack/cod-107",
        "cod103-stack/cod-108",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>();
    if !yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "branches"]),
        &pull_request_bases,
    ) {
        issues.push(
            "FAIL: workflow-trigger-invalid: CI pull_request branches must contain exactly main and the five approved COD-103 stack bases.".to_string(),
        );
    }
    activities(ci, issues);
    other_events(ci, issues);
}
fn other_events(ci: &YamlValue, issues: &mut Vec<String>) {
    let ci_events = yaml_mapping_key_set(yaml_path(ci, &["on"])).unwrap_or_default();
    if ci_events.contains("pull_request_target") {
        issues.push(
            "FAIL: workflow-privileged-pr-event: CI must not use pull_request_target.".to_string(),
        );
    }
    let push_branches = BTreeSet::from(["main".to_string()]);
    if !yaml_matches_string_set(yaml_path(ci, &["on", "push", "branches"]), &push_branches) {
        issues.push(
            "FAIL: workflow-trigger-invalid: CI push branches must contain only main.".to_string(),
        );
    }
}
fn activities(ci: &YamlValue, issues: &mut Vec<String>) {
    let pull_request_types = BTreeSet::from([
        "opened",
        "synchronize",
        "reopened",
        "edited",
        "labeled",
        "unlabeled",
    ])
    .into_iter()
    .map(str::to_string)
    .collect();
    if !yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "types"]),
        &pull_request_types,
    ) {
        issues.push(
            "FAIL: workflow-trigger-invalid: CI pull_request activities must be opened, synchronize, reopened, edited, labeled, and unlabeled.".to_string(),
        );
    }
}
