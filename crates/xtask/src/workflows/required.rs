use super::*;
pub(super) fn check(ci: &YamlValue, issues: &mut Vec<String>) {
    let required_needs = yaml_path(ci, &["jobs", "required", "needs"])
        .and_then(yaml_string_set)
        .unwrap_or_default();
    let expected_needs: BTreeSet<String> = [
        "classify",
        "fmt",
        "supply-chain",
        "repository-policy",
        "clippy",
        "publish-dry-run",
        "native",
        "native_retention",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    if required_needs != expected_needs {
        issues.push(
            "FAIL: workflow-required-incomplete: required job must depend on selector, every common job, and every full-mode job."
                .to_string(),
        );
    }
}
