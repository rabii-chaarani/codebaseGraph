use super::*;
pub(super) fn check(ci: &YamlValue, release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(ci, &["jobs", "native", "uses"]).and_then(YamlValue::as_str)
        != Some("./.github/workflows/native.yml")
    {
        issues.push(
            "FAIL: workflow-native-reuse-missing: CI native job must call native.yml.".to_string(),
        );
    }
    let supported: BTreeSet<String> = NATIVE_TARGETS
        .iter()
        .map(|t| t.as_str().to_owned())
        .collect();
    matrix(ci, &supported, issues);
    if yaml_path(
        release,
        &["jobs", "rebuild-artifacts", "strategy", "matrix", "target"],
    )
    .and_then(yaml_string_set)
        != Some(supported)
    {
        issues.push("FAIL: native-target-support: release rebuilds must contain exactly macos-arm64 and windows-x86_64.".into());
    }
}
fn matrix(ci: &YamlValue, supported: &BTreeSet<String>, issues: &mut Vec<String>) {
    let ci_targets = yaml_path(ci, &["jobs", "native", "strategy", "matrix", "include"])
        .and_then(YamlValue::as_sequence);
    let actual: BTreeSet<String> = ci_targets
        .into_iter()
        .flatten()
        .filter_map(|t| {
            t.get("target")
                .and_then(YamlValue::as_str)
                .map(str::to_owned)
        })
        .collect();
    if &actual != supported
        || ci_targets.is_none_or(|targets| {
            targets.len() != supported.len()
                || targets
                    .iter()
                    .any(|t| t.get("run-tests").and_then(YamlValue::as_bool) != Some(true))
        })
    {
        issues.push(
            "FAIL: native-target-support: CI must test exactly macos-arm64 and windows-x86_64."
                .into(),
        );
    }
}
