use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

pub(crate) fn crate_preflight_policy_valid(release: &YamlValue) -> bool {
    let job = yaml_path(release, &["jobs", "crate-preflight"]).unwrap_or(&YamlValue::Null);
    let expected_needs = BTreeSet::from(["release-target".to_string(), "ci-gate".to_string()]);
    let expected_outputs = BTreeSet::from([
        "artifact-name".to_string(),
        "run-id".to_string(),
        "run-attempt".to_string(),
    ]);
    let helper_checkout =
        yaml_step_by_name(job, "Check out immutable workflow helper").unwrap_or(&YamlValue::Null);
    let source_checkout =
        yaml_step_by_name(job, "Check out selected package source").unwrap_or(&YamlValue::Null);
    let preflight = yaml_step_by_id(job, "preflight").unwrap_or(&YamlValue::Null);
    let retention = yaml_step_by_name(job, "Retain successful crate preflight report")
        .unwrap_or(&YamlValue::Null);
    let preflight_steps = yaml_path(job, &["steps"]).and_then(YamlValue::as_sequence);
    let run = yaml_path(preflight, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let report_artifact = yaml_path(retention, &["with", "name"]).and_then(YamlValue::as_str);
    let artifact_path = yaml_path(retention, &["with", "path"]).and_then(YamlValue::as_str);
    let preflight_outputs = yaml_path(job, &["outputs"]).unwrap_or(&YamlValue::Null);
    let publish_assets =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    let publish_assets_run = yaml_step_by_name(publish_assets, "Create only the verified release")
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let publish_crate = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    let publish_crate_step =
        yaml_step_by_name(publish_crate, "Publish crates.io package").unwrap_or(&YamlValue::Null);
    let publish_crate_run = yaml_path(publish_crate_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let finalize = yaml_path(release, &["jobs", "finalize-release"]).unwrap_or(&YamlValue::Null);
    let job_condition = yaml_path(job, &["if"]).and_then(YamlValue::as_str);
    let publisher_condition = yaml_path(publish_assets, &["if"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let crate_condition = yaml_path(publish_crate, &["if"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let job_bound = job_condition
        == Some("needs.release-target.outputs.should-publish == 'true' && needs.release-target.outputs.automatic == 'true'")
        && yaml_path(job, &["needs"]).and_then(yaml_string_set) == Some(expected_needs)
        && yaml_path(job, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && preflight_steps.is_some_and(|steps| steps.len() == 4)
        && yaml_mapping_key_set(yaml_path(job, &["permissions"]))
            == Some(BTreeSet::from(["contents".to_string()]))
        && yaml_path(job, &["permissions", "contents"]).and_then(YamlValue::as_str) == Some("read")
        && job.get("environment").is_none()
        && job.get("env").is_none()
        && job.get("continue-on-error").is_none()
        && yaml_mapping_key_set(Some(preflight_outputs)) == Some(expected_outputs)
        && yaml_path(preflight_outputs, &["artifact-name"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.artifact-name }}")
        && yaml_path(preflight_outputs, &["run-id"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.run-id }}")
        && yaml_path(preflight_outputs, &["run-attempt"]).and_then(YamlValue::as_str)
            == Some("${{ steps.preflight.outputs.run-attempt }}");
    let checkouts_valid = yaml_path(helper_checkout, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(helper_checkout, &["with", "ref"]).and_then(YamlValue::as_str)
            == Some("${{ github.workflow_sha }}")
        && yaml_path(helper_checkout, &["with", "path"]).and_then(YamlValue::as_str)
            == Some("workflow-helper")
        && yaml_path(helper_checkout, &["with", "persist-credentials"])
            .and_then(YamlValue::as_bool)
            == Some(false)
        && yaml_path(source_checkout, &["uses"]).and_then(YamlValue::as_str)
            == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(source_checkout, &["with", "ref"]).and_then(YamlValue::as_str) == Some("main")
        && yaml_path(source_checkout, &["with", "fetch-depth"]).and_then(YamlValue::as_i64)
            == Some(0)
        && yaml_path(source_checkout, &["with", "path"]).and_then(YamlValue::as_str)
            == Some("selected-source")
        && yaml_path(source_checkout, &["with", "persist-credentials"])
            .and_then(YamlValue::as_bool)
            == Some(false);
    let preflight_valid = yaml_path(preflight, &["name"]).and_then(YamlValue::as_str)
        == Some("Verify exact-source package and size")
        && yaml_path(preflight, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(preflight, &["env", "SOURCE_SHA"]).and_then(YamlValue::as_str)
            == Some("${{ needs.release-target.outputs.source-sha }}")
        && yaml_path(preflight, &["env", "RELEASE_TAG"]).and_then(YamlValue::as_str)
            == Some("${{ needs.release-target.outputs.tag-name }}")
        && run.contains("[[ \"$SOURCE_SHA\" =~ ^[0-9a-f]{40}$ ]]")
        && run.find("merge-base --is-ancestor \"$SOURCE_SHA\" HEAD")
            .zip(run.find("checkout --detach \"$SOURCE_SHA\""))
            .zip(run.find("cargo run --manifest-path"))
            .is_some_and(|((admit, checkout), cargo)| admit < checkout && checkout < cargo)
        && run.contains("cargo run --manifest-path \"$GITHUB_WORKSPACE/workflow-helper/crates/xtask/Cargo.toml\"")
        && run.contains("release-package-preflight --source-dir \"$GITHUB_WORKSPACE/selected-source\"")
        && run.contains("--source-sha \"$SOURCE_SHA\" --tag \"$RELEASE_TAG\"")
        && run.contains("--output \"$report_dir/crate-preflight.json\"")
        && run.contains("report_dir=\"$RUNNER_TEMP/crate-preflight-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT\"")
        && run.contains("artifact-name=crate-preflight-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT")
        && run.contains("run-id=$GITHUB_RUN_ID")
        && run.contains("run-attempt=$GITHUB_RUN_ATTEMPT")
        && preflight.get("continue-on-error").is_none()
        && preflight.get("if").is_none();
    let report_retained = yaml_path(retention, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a")
        && report_artifact == Some("${{ steps.preflight.outputs.artifact-name }}")
        && artifact_path == Some("${{ runner.temp }}/${{ steps.preflight.outputs.artifact-name }}/crate-preflight.json")
        && yaml_path(retention, &["with", "if-no-files-found"]).and_then(YamlValue::as_str)
            == Some("error")
        && yaml_path(retention, &["with", "retention-days"]).and_then(YamlValue::as_i64) == Some(7)
        && retention.get("if").is_none();
    let publisher_consumer = yaml_path(publish_assets, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| needs.contains("crate-preflight"))
        && publisher_condition.contains("needs.crate-preflight.result == 'success'")
        && publisher_condition.contains("needs.release-target.outputs.automatic == 'true'")
        && publisher_condition.contains("needs.crate-preflight.result == 'skipped'")
        && publisher_condition.contains("needs.release-target.outputs.automatic == 'false'")
        && yaml_path(publish_assets, &["steps"])
            .and_then(YamlValue::as_sequence)
            .is_some_and(|steps| {
                steps.iter().any(|step| {
                    yaml_path(step, &["name"]).and_then(YamlValue::as_str)
                        == Some("Download exact crate preflight report")
                        && yaml_path(step, &["with", "name"]).and_then(YamlValue::as_str)
                            == Some("${{ needs.crate-preflight.outputs.artifact-name }}")
                        && yaml_path(step, &["if"]).and_then(YamlValue::as_str)
                            == Some("needs.release-target.outputs.automatic == 'true'")
                })
            })
        && yaml_path(
            yaml_step_by_name(publish_assets, "Create only the verified release")
                .unwrap_or(&YamlValue::Null),
            &["env", "PREFLIGHT_RESULT"],
        )
        .and_then(YamlValue::as_str)
            == Some("${{ needs.crate-preflight.result }}")
        && publish_assets_run.contains("\"$PREFLIGHT_RUN_ID\" == \"$GITHUB_RUN_ID\"")
        && publish_assets_run.contains("crate-preflight-$GITHUB_RUN_ID-$PREFLIGHT_ATTEMPT")
        && publish_assets_run
            .contains(".source_sha == $sha and .version == $version and .tag_name == $tag");
    let crate_consumer = yaml_path(publish_crate, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| {
            needs.contains("crate-preflight") && needs.contains("publish-release-assets")
        })
        && crate_condition.contains("needs.crate-preflight.result == 'success'")
        && crate_condition.contains("needs.publish-release-assets.result == 'success'")
        && crate_condition.contains("needs.release-target.outputs.automatic == 'true'")
        && yaml_path(
            yaml_step_by_name(publish_crate, "Download exact crate preflight report")
                .unwrap_or(&YamlValue::Null),
            &["with", "name"],
        )
        .and_then(YamlValue::as_str)
            == Some("${{ needs.crate-preflight.outputs.artifact-name }}")
        && yaml_path(publish_crate_step, &["env", "PREFLIGHT_RESULT"]).and_then(YamlValue::as_str)
            == Some("${{ needs.crate-preflight.result }}")
        && publish_crate_run.contains("\"$PREFLIGHT_RUN_ID\" == \"$GITHUB_RUN_ID\"")
        && publish_crate_run.contains("git rev-parse HEAD")
        && publish_crate_run.contains("cargo publish --locked");
    let finalization_ordered = yaml_path(finalize, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| {
            needs.contains("publish-crate") && needs.contains("publish-release-assets")
        })
        && yaml_path(finalize, &["if"])
            .and_then(YamlValue::as_str)
            .is_some_and(|condition| {
                condition.contains("needs.publish-crate.result == 'success'")
                    && condition.contains("needs.publish-release-assets.result == 'success'")
            });
    job_bound
        && checkouts_valid
        && preflight_valid
        && report_retained
        && publisher_consumer
        && crate_consumer
        && finalization_ordered
}
