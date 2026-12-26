use super::*;
pub(crate) fn check_workflows(issues: &mut Vec<String>) {
    let paths = [
        ".github/workflows/ci.yml",
        ".github/workflows/native.yml",
        ".github/workflows/release.yml",
    ];
    let mut parsed = BTreeMap::new();
    for workflow in paths {
        let Ok(text) = fs::read_to_string(workflow) else {
            issues.push(format!("FAIL: workflow-missing: {workflow} is required."));
            continue;
        };
        check_tools(workflow, &text, issues);
        match yaml_serde::from_str::<YamlValue>(&text) {
            Ok(value) => {
                parsed.insert(workflow, value);
            }
            Err(error) => issues.push(format!(
                "FAIL: workflow-yaml-invalid: {workflow} is not valid YAML: {error}."
            )),
        }
    }
    if let (Some(ci), Some(native), Some(release)) = (
        parsed.get(".github/workflows/ci.yml"),
        parsed.get(".github/workflows/native.yml"),
        parsed.get(".github/workflows/release.yml"),
    ) {
        check_workflow_policy(ci, native, release, issues);
    }
}
pub(super) fn check_tools(workflow: &str, text: &str, issues: &mut Vec<String>) {
    let workflow_forbidden = [
        concat!("actions/setup-", "python"),
        concat!("python", " "),
        concat!("p", "ip", " "),
        concat!("py", "test"),
        concat!("ru", "ff"),
        concat!("p", "ip", "-audit"),
        "scripts/",
    ];
    for forbidden in workflow_forbidden {
        if text.contains(forbidden) {
            issues.push(format!(
                "FAIL: workflow-python-tooling-present: {workflow} contains {forbidden}."
            ));
        }
    }
}
