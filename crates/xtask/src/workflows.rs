mod ci;
mod cohorts;
mod path;
use ci::check_ci_workflow;
pub(crate) use path::yaml_path;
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

mod loader;
mod native;
mod required;
mod search;
mod sets;
mod steps;
mod targets;
#[cfg(test)]
mod tests;
mod triggers;
pub(crate) use loader::check_workflows;
use native::check_native_workflow;
pub(crate) use search::yaml_contains_string;
pub(crate) use sets::*;
pub(crate) use steps::*;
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

#[cfg(test)]
pub(crate) fn workflow_yaml_error(text: &str) -> Option<String> {
    yaml_serde::from_str::<YamlValue>(text)
        .err()
        .map(|error| error.to_string())
}

fn required_inputs_match(required_step: &yaml_serde::Value) -> bool {
    yaml_path(required_step, &["env", "RESULTS"]).and_then(yaml_serde::Value::as_str)
        == Some("${{ toJSON(needs) }}")
        && yaml_path(required_step, &["env", "DECISION"]).and_then(yaml_serde::Value::as_str)
            == Some("${{ needs.classify.outputs.decision }}")
}
