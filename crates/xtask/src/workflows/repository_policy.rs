use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

pub(crate) fn ci_repository_policy_valid(ci: &YamlValue) -> bool {
    let job = yaml_path(ci, &["jobs", "repository-policy"]).unwrap_or(&YamlValue::Null);
    let steps = yaml_path(job, &["steps"]).and_then(YamlValue::as_sequence);
    let purpose = yaml_step_by_id(job, "purpose").unwrap_or(&YamlValue::Null);
    let checkout = yaml_step_by_name(job, "Check out tested source").unwrap_or(&YamlValue::Null);
    let policy =
        yaml_step_by_name(job, "Check repository release policy").unwrap_or(&YamlValue::Null);
    let regression = yaml_step_by_name(job, "Check classifier and workflow regressions")
        .unwrap_or(&YamlValue::Null);
    let permissions = BTreeSet::from(["contents".to_string(), "pull-requests".to_string()]);
    let purpose_run = yaml_path(purpose, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let policy_run = yaml_path(policy, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let purpose_valid = yaml_path(purpose, &["name"]).and_then(YamlValue::as_str)
        == Some("Read current policy purpose")
        && yaml_path(purpose, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(purpose, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && yaml_path(purpose, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && purpose.get("if").is_none()
        && purpose.get("continue-on-error").is_none()
        && purpose_run.contains("set -euo pipefail")
        && purpose_run.contains("GITHUB_EVENT_NAME")
        && purpose_run.contains("GITHUB_REPOSITORY")
        && purpose_run.contains("GITHUB_SHA")
        && purpose_run.contains("GITHUB_REF")
        && purpose_run.contains("REPOSITORY_ID")
        && purpose_run.contains("gh api \"repos/$GITHUB_REPOSITORY/pulls/$number\"")
        && purpose_run.contains("($event[0].pull_request | identity)")
        && purpose_run.contains(".state == \"open\"")
        && purpose_run.contains(
            ".head.ref == \"release-please--branches--main--components--codebase-graph\"",
        )
        && purpose_run.contains(".head.repo.full_name == $repository")
        && purpose_run.contains(".head.repo.id == $event[0].pull_request.head.repo.id")
        && purpose_run.contains(".base.sha == $event[0].pull_request.base.sha")
        && purpose_run.contains(".head.sha == $event[0].pull_request.head.sha")
        && purpose_run.contains("Unsupported repository-policy event")
        && purpose_run.contains("release-candidate=%s")
        && !purpose_run.contains("|| candidate=false")
        && !purpose_run.contains("cargo run");
    let checkout_valid = yaml_path(checkout, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(checkout, &["with", "ref"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(checkout, &["with", "persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
        && checkout.get("if").is_none();
    let candidate_append = "true) args+=(--release-candidate) ;;";
    let ordinary_branch = "false) ;;";
    let policy_valid = yaml_path(policy, &["name"]).and_then(YamlValue::as_str)
        == Some("Check repository release policy")
        && yaml_path(policy, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(policy, &["env", "TESTED_SHA"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(policy, &["env", "RELEASE_CANDIDATE"]).and_then(YamlValue::as_str)
            == Some("${{ steps.purpose.outputs.release-candidate }}")
        && policy.get("if").is_none()
        && policy.get("continue-on-error").is_none()
        && policy_run.contains("args=(release-gate --source-sha \"$TESTED_SHA\")")
        && policy_run.contains(candidate_append)
        && policy_run.contains(ordinary_branch)
        && policy_run.contains("Invalid repository-policy purpose")
        && policy_run.contains("cargo run -p xtask --locked -- \"${args[@]}\"")
        && !policy_run.contains("--allow-dirty");
    let regression_valid = yaml_path(regression, &["run"]).and_then(YamlValue::as_str)
        == Some("cargo test -p xtask --locked")
        && regression.get("if").is_none();
    yaml_path(job, &["name"]).and_then(YamlValue::as_str) == Some("repository policy")
        && yaml_path(job, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && yaml_mapping_key_set(yaml_path(job, &["permissions"])) == Some(permissions)
        && yaml_path(job, &["permissions", "contents"]).and_then(YamlValue::as_str) == Some("read")
        && yaml_path(job, &["permissions", "pull-requests"]).and_then(YamlValue::as_str)
            == Some("read")
        && job.get("if").is_none()
        && job.get("continue-on-error").is_none()
        && job.get("environment").is_none()
        && job.get("env").is_none()
        && steps.is_some_and(|steps| steps.len() == 4)
        && purpose_valid
        && checkout_valid
        && policy_valid
        && regression_valid
}
