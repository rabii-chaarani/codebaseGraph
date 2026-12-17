use crate::workflows::ci_repository_policy_valid;
use crate::workflows::yaml_contains_string;
use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_matches_string_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

mod classifier;
mod decision;
mod identity;
mod objects;
mod policy;
mod required;
#[cfg(test)]
mod tests;
mod triggers;
mod trusted;
pub(crate) fn ci_mode_policy_valid(ci: &YamlValue, issues: &mut Vec<String>) {
    if !triggers::valid(ci) {
        issues.push("FAIL: ci-mode-trigger-invalid: preserve main push and the exact approved pull request bases and activities.".to_string());
    }

    let jobs = yaml_path(ci, &["jobs"]).unwrap_or(&YamlValue::Null);
    let classify = yaml_path(ci, &["jobs", "classify"]).unwrap_or(&YamlValue::Null);
    if !classifier::valid(classify) {
        issues.push("FAIL: ci-mode-classifier-invalid: classify must bind current trusted identity, immutable B execution, separate H objects, and a validated full/lightweight decision.".to_string());
    }

    if !policy::valid(ci, jobs) {
        issues.push("FAIL: repository-policy-job-invalid: repository-policy must own exactly one release-gate and the bounded xtask regression suite.".to_string());
    }

    let full_jobs_valid = ["clippy", "publish-dry-run", "native"].iter().all(|job| {
        yaml_path(jobs, &[job, "needs"])
            .and_then(yaml_string_set)
            .is_some_and(|needs| needs.contains("classify"))
            && yaml_path(jobs, &[job, "if"]).and_then(YamlValue::as_str)
                == Some("needs.classify.outputs.mode == 'full'")
    });
    if !full_jobs_valid {
        issues.push("FAIL: ci-mode-full-jobs-invalid: each heavy job must require the explicit full selector result.".to_string());
    }

    if !required::valid(jobs) {
        issues.push("FAIL: ci-mode-required-invalid: required must check the exact eight result keys, decision identity, mode-specific results, and final PR freshness.".to_string());
    }
}
