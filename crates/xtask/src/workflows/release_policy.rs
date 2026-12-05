use crate::workflows::crate_preflight_policy_valid;
use crate::workflows::yaml_contains_string;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

pub(super) fn check_release_workflow(release: &YamlValue, issues: &mut Vec<String>) {
    check_release_trigger(release, issues);
    check_release_identity(release, issues);
    check_release_publication(release, issues);
}

fn check_release_trigger(release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(release, &["on", "push"]).is_some() {
        issues.push(
            "FAIL: release-direct-push-trigger: release must wait for the completed CI workflow."
                .to_string(),
        );
    }
    for (field, expected) in [
        ("workflows", BTreeSet::from(["CI".to_string()])),
        ("types", BTreeSet::from(["completed".to_string()])),
        ("branches", BTreeSet::from(["main".to_string()])),
    ] {
        let actual = yaml_path(release, &["on", "workflow_run", field])
            .and_then(yaml_string_set)
            .unwrap_or_default();
        if actual != expected {
            issues.push(format!(
                "FAIL: release-workflow-run-trigger: release workflow_run {field} is invalid."
            ));
        }
    }
    if yaml_path(release, &["on", "workflow_dispatch"]).is_none() {
        issues.push(
            "FAIL: release-manual-trigger-missing: release must retain workflow_dispatch recovery."
                .to_string(),
        );
    }
    if yaml_path(release, &["concurrency", "group"]).and_then(YamlValue::as_str)
        != Some("release-main")
        || yaml_path(release, &["concurrency", "cancel-in-progress"]).and_then(YamlValue::as_bool)
            != Some(false)
        || yaml_path(release, &["concurrency", "queue"]).and_then(YamlValue::as_str) != Some("max")
    {
        issues.push(
            "FAIL: release-concurrency-invalid: automatic releases must serialize as release-main without cancellation."
                .to_string(),
        );
    }
}

fn check_release_identity(release: &YamlValue, issues: &mut Vec<String>) {
    let release_target =
        yaml_path(release, &["jobs", "release-target"]).unwrap_or(&YamlValue::Null);
    for marker in [
        "github.event_name == 'workflow_run'",
        "github.event.workflow_run.event == 'push'",
        "github.event.workflow_run.head_branch == 'main'",
        "github.event.workflow_run.conclusion == 'success'",
    ] {
        if !yaml_path(release_target, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-success-guard-missing: target must require {marker}."
            ));
        }
    }
    let verified = yaml_step_by_id(release_target, "verified").unwrap_or(&YamlValue::Null);
    for (field, expected) in [
        (
            "ci-run-id",
            "${{ github.event.workflow_run.id || inputs.resume-ci-run }}",
        ),
        ("expected-sha", "${{ github.event.workflow_run.head_sha }}"),
        (
            "require-release",
            "${{ github.event_name == 'workflow_dispatch' }}",
        ),
    ] {
        if yaml_path(verified, &["with", field]).and_then(YamlValue::as_str) != Some(expected) {
            issues.push(format!(
                "FAIL: release-trigger-binding-missing: verified {field} must bind {expected}."
            ));
        }
    }
    if yaml_path(verified, &["uses"]).and_then(YamlValue::as_str)
        != Some("./.github/actions/verified-release")
    {
        issues.push(
            "FAIL: release-trigger-binding-missing: use the shared exact-release verifier.".into(),
        );
    }
    let release_please =
        yaml_path(release, &["jobs", "release-please"]).unwrap_or(&YamlValue::Null);
    let action = yaml_step_by_id(release_please, "release").unwrap_or(&YamlValue::Null);
    if yaml_path(action, &["uses"]).and_then(YamlValue::as_str)
        != Some("googleapis/release-please-action@45996ed1f6d02564a971a2fa1b5860e934307cf7")
    {
        issues
            .push("FAIL: release-please-action-missing: retain the pinned proposal action.".into());
    }
    if yaml_path(action, &["with", "skip-github-release"]).and_then(YamlValue::as_bool)
        != Some(true)
    {
        issues.push(
            "FAIL: release-publication-gate-missing: release-please must never create tags.".into(),
        );
    }
    let publisher =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    let recheck = yaml_step_by_id(publisher, "verified").unwrap_or(&YamlValue::Null);
    if yaml_path(recheck, &["uses"]).and_then(YamlValue::as_str)
        != Some("./.github/actions/verified-release")
        || yaml_path(recheck, &["with", "require-release"]).and_then(YamlValue::as_str)
            != Some("true")
        || yaml_path(recheck, &["with", "expected-sha"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.source-sha }}")
        || yaml_path(recheck, &["with", "ci-run-id"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.ci-run-id }}")
    {
        issues.push("FAIL: release-publication-revalidation-missing: recheck exact CI and release identity before mutation.".into());
    }
    let create = yaml_step_by_name(publisher, "Create only the verified release")
        .unwrap_or(&YamlValue::Null);
    for marker in [
        "tag_sha",
        "SOURCE_SHA",
        "VERIFIED_PR",
        "RELEASE_PR",
        "target_commitish: .source_sha",
        "git/refs",
        "make_latest",
    ] {
        if !yaml_contains_string(create, marker) {
            issues.push(format!(
                "FAIL: release-exact-publisher-missing: creation must preserve {marker}."
            ));
        }
    }
    for marker in [
        "always()",
        "needs.validate-artifacts.result == 'success'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ] {
        if !yaml_path(publisher, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-publication-gate-missing: publisher requires {marker}."
            ));
        }
    }
    let crate_job = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    for marker in [
        "always()",
        "needs.publish-release-assets.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ] {
        if !yaml_path(crate_job, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-publication-gate-missing: crate job requires {marker}."
            ));
        }
    }
    for job in [
        release_target,
        publisher,
        yaml_path(release, &["jobs", "ci-gate"]).unwrap_or(&YamlValue::Null),
    ] {
        if yaml_contains_string(job, "github.sha") {
            issues.push(
                "FAIL: release-github-sha-forbidden: source identity must come from verified CI."
                    .into(),
            );
        }
    }
    let proposal = yaml_step_by_id(release_please, "proposal").unwrap_or(&YamlValue::Null);
    for marker in [
        "main_sha",
        "actions/workflows/ci.yml/runs",
        "autorelease: pending",
        "::error::",
        "resume-ci-run",
    ] {
        if !yaml_contains_string(proposal, marker) {
            issues.push(format!(
                "FAIL: release-proposal-gate-missing: proposal preflight requires {marker}."
            ));
        }
    }
}

fn check_release_publication(release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(release, &["jobs", "ci-gate", "permissions", "actions"])
        .and_then(YamlValue::as_str)
        != Some("read")
        || yaml_path(release, &["jobs", "ci-gate", "outputs", "ci-run-id"]).is_none()
    {
        issues.push(
            "FAIL: release-exact-sha-gate-missing: release must resolve an exact-SHA CI run with actions: read."
                .to_string(),
        );
    }
    let ci_gate = yaml_path(release, &["jobs", "ci-gate"]).unwrap_or(&YamlValue::Null);
    let ci_gate_step = yaml_step_by_id(ci_gate, "wait").unwrap_or(&YamlValue::Null);
    for (field, expected) in [
        ("AUTOMATIC", "${{ needs.release-target.outputs.automatic }}"),
        (
            "REQUESTED_CI_RUN_ID",
            "${{ needs.release-target.outputs.ci-run-id }}",
        ),
    ] {
        if yaml_path(ci_gate_step, &["env", field]).and_then(YamlValue::as_str) != Some(expected) {
            issues.push(format!(
                "FAIL: release-trigger-run-validation-missing: CI gate {field} must bind {expected}."
            ));
        }
    }
    for marker in [
        "if [[ \"$AUTOMATIC\" == 'true' ]]",
        "actions/runs/$REQUESTED_CI_RUN_ID",
        ".github/workflows/ci.yml",
        ".event == \"push\"",
        ".head_branch == \"main\"",
        ".status == \"completed\"",
        ".conclusion == \"success\"",
    ] {
        if !yaml_path(ci_gate_step, &["run"]).is_some_and(|run| yaml_contains_string(run, marker)) {
            issues.push(format!(
                "FAIL: release-trigger-run-validation-missing: exact triggering CI validation must contain {marker}."
            ));
        }
    }
    let select_artifacts =
        yaml_path(release, &["jobs", "select-artifacts"]).unwrap_or(&YamlValue::Null);
    let select_step = yaml_step_by_id(select_artifacts, "select").unwrap_or(&YamlValue::Null);
    if yaml_path(select_step, &["env", "AUTOMATIC"]).and_then(YamlValue::as_str)
        != Some("${{ needs.release-target.outputs.automatic }}")
        || !yaml_path(select_step, &["run"]).is_some_and(|run| {
            yaml_contains_string(run, "\"$AUTOMATIC\" == 'false'")
                && yaml_contains_string(run, "rebuild-if-missing")
        })
    {
        issues.push(
            "FAIL: release-automatic-rebuild: all-target rebuild recovery must remain manual-only."
                .to_string(),
        );
    }
    if yaml_path(release, &["jobs", "rebuild-artifacts", "uses"]).and_then(YamlValue::as_str)
        != Some("./.github/workflows/native.yml")
    {
        issues.push(
            "FAIL: release-recovery-reuse-missing: recovery must call native.yml.".to_string(),
        );
    }
    let Some(jobs) = yaml_path(release, &["jobs"]).and_then(YamlValue::as_mapping) else {
        issues.push("FAIL: release-jobs-missing: release workflow jobs are required.".to_string());
        return;
    };
    let publishers: Vec<&YamlValue> = jobs
        .values()
        .filter(|job| yaml_contains_string(job, "gh release upload"))
        .collect();
    if publishers.len() != 1
        || !yaml_contains_string(
            yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null),
            "gh release upload",
        )
    {
        issues.push(
            "FAIL: release-publisher-count: exactly one publish-release-assets job may upload release assets."
                .to_string(),
        );
    }
    if yaml_path(
        release,
        &["jobs", "publish-release-assets", "permissions", "contents"],
    )
    .and_then(YamlValue::as_str)
        != Some("write")
        || yaml_path(
            release,
            &["jobs", "publish-release-assets", "environment", "name"],
        )
        .and_then(YamlValue::as_str)
            != Some("cargo")
    {
        issues.push(
            "FAIL: release-publisher-permissions: the single publisher must use contents: write in cargo."
                .to_string(),
        );
    }
    let publish_crate = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    if !crate_preflight_policy_valid(release)
        || !yaml_contains_string(publish_crate, "cargo publish --locked")
    {
        issues.push(
            "FAIL: release-publish-gate-missing: selected source must pass crate preflight before the ordinary locked crate upload."
                .to_string(),
        );
    }
    let publish_step =
        yaml_step_by_name(publish_crate, "Publish crates.io package").unwrap_or(&YamlValue::Null);
    let publish_run = yaml_path(publish_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    if yaml_path(publish_step, &["env", "CRATE_NAME"]).and_then(YamlValue::as_str)
        != Some("codebase-graph")
        || yaml_path(publish_step, &["env", "CRATE_VERSION"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.version }}")
        || publish_run.matches("if version_is_published").count() < 2
        || [
            "https://crates.io/api/v1/crates/$CRATE_NAME/$CRATE_VERSION",
            "max_attempts=4",
            "for (( attempt=1; attempt<=max_attempts; attempt++ ))",
            "sleep_seconds=$((15 * attempt))",
        ]
        .iter()
        .any(|marker| !publish_run.contains(marker))
    {
        issues.push(
            "FAIL: release-publish-retry-missing: crate publication must use bounded, registry-aware retries."
                .to_string(),
        );
    }
}
