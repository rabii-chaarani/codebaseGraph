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

pub(crate) fn ci_mode_policy_valid(ci: &YamlValue, issues: &mut Vec<String>) {
    let expected_bases = BTreeSet::from([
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
    let expected_events = BTreeSet::from([
        "opened",
        "synchronize",
        "reopened",
        "edited",
        "labeled",
        "unlabeled",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>();
    if !yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "branches"]),
        &expected_bases,
    ) || !yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "types"]),
        &expected_events,
    ) || !yaml_matches_string_set(
        yaml_path(ci, &["on", "push", "branches"]),
        &BTreeSet::from(["main".to_string()]),
    ) || yaml_mapping_key_set(yaml_path(ci, &["on"]))
        != Some(BTreeSet::from([
            "pull_request".to_string(),
            "push".to_string(),
        ]))
    {
        issues.push("FAIL: ci-mode-trigger-invalid: preserve main push and the exact approved pull request bases and activities.".to_string());
    }

    let jobs = yaml_path(ci, &["jobs"]).unwrap_or(&YamlValue::Null);
    let classify = yaml_path(ci, &["jobs", "classify"]).unwrap_or(&YamlValue::Null);
    let identity = yaml_step_by_id(classify, "identity").unwrap_or(&YamlValue::Null);
    let trusted_base = yaml_step_by_id(classify, "trusted-base").unwrap_or(&YamlValue::Null);
    let git_objects = yaml_step_by_id(classify, "git-objects").unwrap_or(&YamlValue::Null);
    let decision = yaml_step_by_id(classify, "decision").unwrap_or(&YamlValue::Null);
    let classify_outputs = yaml_path(classify, &["outputs"]).unwrap_or(&YamlValue::Null);
    let classify_perms = yaml_path(classify, &["permissions"]).unwrap_or(&YamlValue::Null);
    let trusted_run = yaml_path(trusted_base, &["with"]).unwrap_or(&YamlValue::Null);
    let objects_run = yaml_path(git_objects, &["with"]).unwrap_or(&YamlValue::Null);
    let identity_run = yaml_path(identity, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let decision_run = yaml_path(decision, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let expected_classify_outputs = BTreeSet::from(["mode".to_string(), "decision".to_string()]);
    let classify_valid = yaml_path(classify, &["name"]).and_then(YamlValue::as_str)
        == Some("classify CI mode")
        && yaml_path(classify_perms, &["contents"]).and_then(YamlValue::as_str) == Some("read")
        && yaml_path(classify_perms, &["pull-requests"]).and_then(YamlValue::as_str)
            == Some("read")
        && yaml_mapping_key_set(Some(classify_outputs)) == Some(expected_classify_outputs)
        && yaml_path(classify_outputs, &["mode"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.mode }}")
        && yaml_path(classify_outputs, &["decision"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.decision }}")
        && yaml_path(identity, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && yaml_path(identity, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && identity_run.contains(".user.id == 41898282")
        && identity_run.contains("autorelease: pending")
        && identity_run.contains("$main[0].object.sha")
        && yaml_path(trusted_base, &["if"]).and_then(YamlValue::as_str)
            == Some("steps.identity.outputs.candidate == 'true'")
        && yaml_path(trusted_base, &["continue-on-error"]).and_then(YamlValue::as_bool)
            == Some(true)
        && yaml_path(trusted_run, &["ref"]).and_then(YamlValue::as_str)
            == Some("${{ steps.identity.outputs.base_sha }}")
        && yaml_path(trusted_run, &["path"]).and_then(YamlValue::as_str) == Some("trusted-base")
        && yaml_path(trusted_run, &["persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
        && yaml_path(git_objects, &["if"]).and_then(YamlValue::as_str)
            == Some("steps.identity.outputs.candidate == 'true'")
        && yaml_path(git_objects, &["continue-on-error"]).and_then(YamlValue::as_bool)
            == Some(true)
        && yaml_path(objects_run, &["ref"]).and_then(YamlValue::as_str)
            == Some("${{ steps.identity.outputs.base_sha }}")
        && yaml_path(objects_run, &["path"]).and_then(YamlValue::as_str) == Some("git-objects")
        && yaml_path(objects_run, &["persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
        && yaml_path(decision, &["env", "CANDIDATE"]).and_then(YamlValue::as_str)
            == Some("${{ steps.identity.outputs.candidate }}")
        && yaml_path(decision, &["env", "TRUSTED_BASE_OUTCOME"]).and_then(YamlValue::as_str)
            == Some("${{ steps.trusted-base.outcome }}")
        && yaml_path(decision, &["env", "OBJECT_STORE_OUTCOME"]).and_then(YamlValue::as_str)
            == Some("${{ steps.git-objects.outcome }}")
        && decision_run.contains("trusted-base/crates/xtask/src/ci.rs")
        && decision_run.contains("git-objects")
        && decision_run.contains("cargo run -p xtask --locked --")
        && decision_run.contains("ci-mode --repo")
        && decision_run.contains("classifier-invalid-output")
        && decision_run.contains("positive_metadata");
    if !classify_valid {
        issues.push("FAIL: ci-mode-classifier-invalid: classify must bind current trusted identity, immutable B execution, separate H objects, and a validated full/lightweight decision.".to_string());
    }

    let policy = yaml_path(jobs, &["repository-policy"]).unwrap_or(&YamlValue::Null);
    let policy_steps = yaml_path(policy, &["steps"]).and_then(YamlValue::as_sequence);
    let policy_runs: Vec<&str> = policy_steps
        .into_iter()
        .flatten()
        .filter_map(|step| yaml_path(step, &["run"]).and_then(YamlValue::as_str))
        .collect();
    let publication_job = yaml_path(jobs, &["publish-dry-run"]).unwrap_or(&YamlValue::Null);
    let policy_gate = yaml_step_by_name(policy, "Check repository release policy")
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let release_gate_steps = policy_steps
        .into_iter()
        .flatten()
        .filter(|step| {
            yaml_path(step, &["name"]).and_then(YamlValue::as_str)
                == Some("Check repository release policy")
                && yaml_path(step, &["run"])
                    .and_then(YamlValue::as_str)
                    .is_some_and(|run| run.contains("args=(release-gate --source-sha"))
        })
        .count();
    let repository_policy_valid = ci_repository_policy_valid(ci)
        && release_gate_steps == 1
        && policy_runs.len() == 3
        && policy_runs
            .iter()
            .filter(|run| **run == "cargo test -p xtask --locked")
            .count()
            == 1
        && policy_gate.contains("args=(release-gate --source-sha")
        && !yaml_contains_string(
            publication_job,
            "cargo run -p xtask --locked -- release-gate",
        );
    if !repository_policy_valid {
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

    let required = yaml_path(jobs, &["required"]).unwrap_or(&YamlValue::Null);
    let required_step = yaml_step_by_name(required, "Require current mode and mandatory jobs")
        .unwrap_or(&YamlValue::Null);
    let required_run = yaml_path(required_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let required_needs = BTreeSet::from([
        "classify",
        "fmt",
        "supply-chain",
        "repository-policy",
        "clippy",
        "publish-dry-run",
        "native",
        "native_retention",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>();
    let needs = yaml_path(required, &["needs"]).and_then(yaml_string_set);
    let required_valid = needs == Some(required_needs)
        && yaml_path(required, &["if"]).and_then(YamlValue::as_str) == Some("${{ always() }}")
        && yaml_path(required_step, &["env", "RESULTS"]).and_then(YamlValue::as_str)
            == Some("${{ toJSON(needs) }}")
        && yaml_path(required_step, &["env", "DECISION"]).and_then(YamlValue::as_str)
            == Some("${{ needs.classify.outputs.decision }}")
        && yaml_path(required_step, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && required_run.contains("repository-policy")
        && required_run.contains("native_retention")
        && required_run.contains("positive_metadata")
        && required_run.contains("GITHUB_STEP_SUMMARY")
        && required_run.contains("git/ref/heads/main")
        && required_run.contains("pulls/$number");
    if !required_valid {
        issues.push("FAIL: ci-mode-required-invalid: required must check the exact eight result keys, decision identity, mode-specific results, and final PR freshness.".to_string());
    }
}
