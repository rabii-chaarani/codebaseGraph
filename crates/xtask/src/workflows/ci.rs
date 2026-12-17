use super::*;
pub(super) fn check_ci_workflow(
    ci: &YamlValue,
    native: &YamlValue,
    release: &YamlValue,
    issues: &mut Vec<String>,
) {
    triggers::check(ci, issues);
    targets::check(ci, release, issues);
    required::check(ci, issues);
    if !native_retention_policy_valid(ci, native) {
        issues.push(
            "FAIL: native-retention-policy-invalid: retention must remain COD-107-only without skipping native verification."
                .to_string(),
        );
    }
    publication(ci, issues);
}
fn publication(ci: &YamlValue, issues: &mut Vec<String>) {
    let ci_publish = yaml_path(ci, &["jobs", "publish-dry-run"]).unwrap_or(&YamlValue::Null);
    if !yaml_contains_string(ci_publish, "cargo package --locked --no-verify")
        || !yaml_contains_string(ci_publish, "verify-crate-size")
    {
        issues.push(
            "FAIL: crates-io-package-size-gate-missing: CI must reject .crate files above the registry limit."
                .to_string(),
        );
    }
    if yaml_path(ci, &["jobs", "required", "if"]).and_then(YamlValue::as_str)
        != Some("${{ always() }}")
    {
        issues.push(
            "FAIL: workflow-required-condition: required job must use if: always().".to_string(),
        );
    }
}
