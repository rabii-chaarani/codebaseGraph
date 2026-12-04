mod ci_mode;
mod native_retention;
mod package_policy;
mod release_policy;
mod repository_policy;

use ci_mode::ci_mode_policy_valid;
pub(crate) use native_retention::native_retention_policy_valid;
pub(crate) use package_policy::crate_preflight_policy_valid;
use repository_policy::ci_repository_policy_valid;

use crate::native_target::NATIVE_TARGETS;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use yaml_serde::Value as YamlValue;

pub(crate) fn check_workflows_command() -> Result<(), String> {
    let mut issues = Vec::new();
    check_workflows(&mut issues);
    if issues.is_empty() {
        println!("workflow policy passed");
        Ok(())
    } else {
        for issue in &issues {
            eprintln!("{issue}");
        }
        Err("workflow policy failed".to_string())
    }
}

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

pub(crate) fn check_workflow_policy(
    ci: &YamlValue,
    native: &YamlValue,
    release: &YamlValue,
    issues: &mut Vec<String>,
) {
    ci_mode_policy_valid(ci, issues);
    if !ci_repository_policy_valid(ci) {
        issues.push("FAIL: repository-policy-job-invalid: the always-mandatory policy job must validate purpose, check out tested source, and run release-gate with its source identity.".into());
    }
    if !crate_preflight_policy_valid(release) {
        issues.push("FAIL: release-crate-preflight-invalid: automatic crate publication must consume only a same-run exact-source preflight report; legacy assets-only mode may skip it.".into());
    }
    check_ci_workflow(ci, native, release, issues);
    check_native_workflow(native, issues);
    release_policy::check_release_workflow(release, issues);
}

fn check_ci_workflow(
    ci: &YamlValue,
    native: &YamlValue,
    release: &YamlValue,
    issues: &mut Vec<String>,
) {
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
    if actual != supported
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
    if yaml_path(
        release,
        &["jobs", "rebuild-artifacts", "strategy", "matrix", "target"],
    )
    .and_then(yaml_string_set)
        != Some(supported)
    {
        issues.push("FAIL: native-target-support: release rebuilds must contain exactly macos-arm64 and windows-x86_64.".into());
    }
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
    if !native_retention_policy_valid(ci, native) {
        issues.push(
            "FAIL: native-retention-policy-invalid: retention must remain COD-107-only without skipping native verification."
                .to_string(),
        );
    }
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

fn check_native_workflow(native: &YamlValue, issues: &mut Vec<String>) {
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
    if yaml_path(native, &["jobs", "tests", "if"]).and_then(YamlValue::as_str) != Some("inputs.run-tests")
        || yaml_path(native, &["jobs", "tests", "strategy", "fail-fast"]).and_then(YamlValue::as_bool) != Some(false)
        || yaml_path(native, &["jobs", "tests", "strategy", "matrix", "cohort"]).and_then(yaml_string_set)
            != Some(BTreeSet::from(["unit".to_string(), "generation".to_string(), "integration".to_string()]))
        || yaml_path(native, &["jobs", "tests", "strategy", "matrix", "shard"]).and_then(YamlValue::as_str)
            != Some("${{ fromJSON(inputs.target == 'windows-x86_64' && '[1,2,3,4]' || '[0]') }}")
        || yaml_path(native, &["jobs", "native", "needs"]).and_then(YamlValue::as_str) != Some("tests")
        || yaml_path(native, &["jobs", "native", "if"]).and_then(YamlValue::as_str)
            != Some("${{ always() && !cancelled() && (!inputs.run-tests || needs.tests.result == 'success') }}")
    {
        issues.push("FAIL: native-test-gate: require all three macOS cohorts and successful tests before artifact production; retain build-only callers.".into());
    }
}

#[cfg(test)]
pub(crate) fn workflow_yaml_error(text: &str) -> Option<String> {
    yaml_serde::from_str::<YamlValue>(text)
        .err()
        .map(|error| error.to_string())
}

pub(crate) fn yaml_path<'a>(value: &'a YamlValue, path: &[&str]) -> Option<&'a YamlValue> {
    let mut current = value;
    for key in path {
        current = current
            .as_mapping()?
            .get(YamlValue::String((*key).to_string()))?;
    }
    Some(current)
}

pub(crate) fn yaml_string_set(value: &YamlValue) -> Option<BTreeSet<String>> {
    value.as_sequence().map(|items| {
        items
            .iter()
            .filter_map(YamlValue::as_str)
            .map(str::to_string)
            .collect()
    })
}

pub(crate) fn yaml_matches_string_set(
    value: Option<&YamlValue>,
    expected: &BTreeSet<String>,
) -> bool {
    value.and_then(YamlValue::as_sequence).is_some_and(|items| {
        items.len() == expected.len()
            && items.iter().all(YamlValue::is_string)
            && yaml_string_set(value.unwrap()) == Some(expected.clone())
    })
}

pub(crate) fn yaml_mapping_key_set(value: Option<&YamlValue>) -> Option<BTreeSet<String>> {
    value?
        .as_mapping()?
        .keys()
        .map(|key| key.as_str().map(str::to_string))
        .collect()
}

pub(crate) fn yaml_step_by_id<'a>(job: &'a YamlValue, id: &str) -> Option<&'a YamlValue> {
    yaml_path(job, &["steps"])?
        .as_sequence()?
        .iter()
        .find(|step| yaml_path(step, &["id"]).and_then(YamlValue::as_str) == Some(id))
}

pub(crate) fn yaml_step_by_name<'a>(job: &'a YamlValue, name: &str) -> Option<&'a YamlValue> {
    yaml_path(job, &["steps"])?
        .as_sequence()?
        .iter()
        .find(|step| yaml_path(step, &["name"]).and_then(YamlValue::as_str) == Some(name))
}

pub(crate) fn yaml_contains_string(value: &YamlValue, needle: &str) -> bool {
    match value {
        YamlValue::String(text) => text.contains(needle),
        YamlValue::Sequence(items) => items.iter().any(|item| yaml_contains_string(item, needle)),
        YamlValue::Mapping(mapping) => mapping.iter().any(|(key, value)| {
            yaml_contains_string(key, needle) || yaml_contains_string(value, needle)
        }),
        YamlValue::Tagged(tagged) => yaml_contains_string(&tagged.value, needle),
        _ => false,
    }
}
