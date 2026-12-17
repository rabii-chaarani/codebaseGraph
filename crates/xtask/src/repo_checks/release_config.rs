use super::*;

pub(super) fn check_release_please_config(issues: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string("release-please-config.json") else {
        issues.push(
            "FAIL: release-please-config-missing: release-please-config.json is required."
                .to_string(),
        );
        return;
    };
    let Ok(parsed) = serde_json::from_str::<Value>(&text) else {
        issues.push(
            "FAIL: release-please-config-invalid: release-please-config.json must be valid JSON."
                .to_string(),
        );
        return;
    };
    let Some(extra_files) = parsed
        .get("packages")
        .and_then(|packages| packages.get("."))
        .and_then(|root| root.get("extra-files"))
        .and_then(Value::as_array)
    else {
        issues.push(
            "FAIL: release-please-config-incomplete: root package must declare extra-files for crates/k-wiki/Cargo.toml."
                .to_string(),
        );
        return;
    };
    check_fields(extra_files, issues)
}
pub(super) fn check_fields(extra_files: &[Value], issues: &mut Vec<String>) {
    let required = [
        ("crates/k-wiki/Cargo.toml", "$.package.version"),
        (
            "crates/k-wiki/Cargo.toml",
            "$.dependencies['codebase-graph'].version",
        ),
    ];
    for (path, jsonpath) in required {
        let present = extra_files.iter().any(|entry| {
            entry.get("type").and_then(Value::as_str) == Some("toml")
                && entry.get("path").and_then(Value::as_str) == Some(path)
                && entry.get("jsonpath").and_then(Value::as_str) == Some(jsonpath)
        });
        if !present {
            issues.push(format!(
                "FAIL: release-please-config-incomplete: root package extra-files must include {path} with {jsonpath}."
            ));
        }
    }
}
