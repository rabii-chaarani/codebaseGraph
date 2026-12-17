use super::*;
pub(super) fn check_native_workflow(native: &YamlValue, issues: &mut Vec<String>) {
    for input in [
        "target",
        "source-sha",
        "run-tests",
        "upload-artifact",
        "artifact-retention-days",
    ] {
        if yaml_path(native, &["on", "workflow_call", "inputs", input]).is_none() {
            issues.push(format!(
                "FAIL: workflow-native-input-missing: native workflow input {input} is required."
            ));
        }
    }
    if yaml_path(native, &["jobs", "native", "permissions", "contents"]).and_then(YamlValue::as_str)
        != Some("read")
    {
        issues.push(
            "FAIL: workflow-native-permissions: native workflow must use contents: read."
                .to_string(),
        );
    }
    super::cohorts::tests_gate(native, issues);
}
