use crate::native_target::NATIVE_TARGETS;
use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

pub(crate) fn native_retention_policy_valid(ci: &YamlValue, native: &YamlValue) -> bool {
    let selector = yaml_path(ci, &["jobs", "native_retention"]).unwrap_or(&YamlValue::Null);
    let selector_steps = yaml_path(selector, &["steps"]).and_then(YamlValue::as_sequence);
    let selector_step = yaml_step_by_id(selector, "decision").unwrap_or(&YamlValue::Null);
    let selector_outputs = yaml_path(selector, &["outputs"]).unwrap_or(&YamlValue::Null);
    let native_job = yaml_path(ci, &["jobs", "native"]).unwrap_or(&YamlValue::Null);
    let native_with = yaml_path(native_job, &["with"]).unwrap_or(&YamlValue::Null);
    let upload_input = yaml_path(
        native,
        &["on", "workflow_call", "inputs", "upload-artifact"],
    )
    .unwrap_or(&YamlValue::Null);
    let retention_input = yaml_path(
        native,
        &["on", "workflow_call", "inputs", "artifact-retention-days"],
    )
    .unwrap_or(&YamlValue::Null);
    let upload_step = yaml_step_by_name(
        yaml_path(native, &["jobs", "native"]).unwrap_or(&YamlValue::Null),
        "Upload internal artifact",
    )
    .unwrap_or(&YamlValue::Null);
    let upload_with = yaml_path(upload_step, &["with"]).unwrap_or(&YamlValue::Null);
    let diagnostics_upload = yaml_step_by_name(
        yaml_path(native, &["jobs", "tests"]).unwrap_or(&YamlValue::Null),
        "Upload native test diagnostics",
    )
    .unwrap_or(&YamlValue::Null);

    let selector_valid = yaml_path(selector, &["name"]).and_then(YamlValue::as_str)
        == Some("native artifact retention")
        && yaml_path(selector, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && selector.get("permissions").is_none()
        && selector.get("environment").is_none()
        && selector.get("env").is_none()
        && selector.get("needs").is_none()
        && selector.get("if").is_none()
        && selector.get("continue-on-error").is_none()
        && selector_steps.is_some_and(|steps| steps.len() == 1)
        && yaml_path(selector_step, &["name"]).and_then(YamlValue::as_str)
            == Some("Select native artifact retention")
        && yaml_path(selector_step, &["id"]).and_then(YamlValue::as_str) == Some("decision")
        && yaml_path(selector_step, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(selector_step, &["run"])
            .and_then(YamlValue::as_str)
            .is_some_and(|run| !run.trim().is_empty())
        && selector_step.get("uses").is_none()
        && selector_step.get("env").is_none()
        && selector_step.get("if").is_none()
        && selector_step.get("continue-on-error").is_none()
        && yaml_mapping_key_set(Some(selector_outputs))
            == Some(BTreeSet::from(["retain".to_string()]))
        && yaml_path(selector_outputs, &["retain"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.retain }}");

    let native_valid = yaml_path(native_job, &["uses"]).and_then(YamlValue::as_str)
        == Some("./.github/workflows/native.yml")
        && yaml_path(native_job, &["needs"]).and_then(yaml_string_set)
            == Some(BTreeSet::from([
                "classify".to_string(),
                "native_retention".to_string(),
            ]))
        && yaml_path(native_job, &["strategy", "matrix", "include"])
            .and_then(YamlValue::as_sequence)
            .is_some_and(|targets| {
                let expected_targets: BTreeSet<String> = NATIVE_TARGETS
                    .iter()
                    .map(|target| target.as_str().to_string())
                    .collect();
                let actual_targets: BTreeSet<String> = targets
                    .iter()
                    .filter_map(|target| {
                        yaml_path(target, &["target"])
                            .and_then(YamlValue::as_str)
                            .map(str::to_string)
                    })
                    .collect();
                targets.len() == expected_targets.len()
                    && actual_targets == expected_targets
                    && targets.iter().all(|target| {
                        yaml_path(target, &["run-tests"]).and_then(YamlValue::as_bool) == Some(true)
                    })
            })
        && yaml_path(native_job, &["if"]).and_then(YamlValue::as_str)
            == Some("needs.classify.outputs.mode == 'full'")
        && native_job.get("continue-on-error").is_none()
        && yaml_path(native_with, &["target"]).and_then(YamlValue::as_str)
            == Some("${{ matrix.target }}")
        && yaml_path(native_with, &["source-sha"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(native_with, &["run-tests"]).and_then(YamlValue::as_str)
            == Some("${{ matrix.run-tests }}")
        && yaml_path(native_with, &["upload-artifact"]).and_then(YamlValue::as_str)
            == Some("${{ fromJSON(needs.native_retention.outputs.retain) }}")
        && yaml_path(native_with, &["artifact-retention-days"]).and_then(YamlValue::as_i64)
            == Some(90)
        && yaml_path(upload_input, &["required"]).and_then(YamlValue::as_bool) == Some(true)
        && yaml_path(upload_input, &["type"]).and_then(YamlValue::as_str) == Some("boolean")
        && yaml_path(retention_input, &["required"]).and_then(YamlValue::as_bool) == Some(true)
        && yaml_path(retention_input, &["type"]).and_then(YamlValue::as_str) == Some("number")
        && yaml_path(upload_step, &["if"]).and_then(YamlValue::as_str)
            == Some("inputs.upload-artifact")
        && yaml_path(upload_step, &["uses"]).and_then(YamlValue::as_str)
            == Some("actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a")
        && yaml_path(upload_with, &["name"]).and_then(YamlValue::as_str)
            == Some("native-${{ inputs.target }}")
        && yaml_path(upload_with, &["path"]).and_then(YamlValue::as_str)
            == Some("dist/${{ inputs.target }}/")
        && yaml_path(upload_with, &["if-no-files-found"]).and_then(YamlValue::as_str)
            == Some("error")
        && yaml_path(upload_with, &["retention-days"]).and_then(YamlValue::as_str)
            == Some("${{ inputs.artifact-retention-days }}")
        && yaml_path(diagnostics_upload, &["if"]).and_then(YamlValue::as_str) == Some("always()")
        && yaml_path(diagnostics_upload, &["with", "retention-days"]).and_then(YamlValue::as_i64)
            == Some(3);

    let required_needs = yaml_path(ci, &["jobs", "required", "needs"])
        .and_then(yaml_string_set)
        .unwrap_or_default();
    let required_step = yaml_step_by_name(
        yaml_path(ci, &["jobs", "required"]).unwrap_or(&YamlValue::Null),
        "Require current mode and mandatory jobs",
    )
    .unwrap_or(&YamlValue::Null);
    let expected_required_needs = BTreeSet::from([
        "classify".to_string(),
        "fmt".to_string(),
        "supply-chain".to_string(),
        "repository-policy".to_string(),
        "clippy".to_string(),
        "publish-dry-run".to_string(),
        "native".to_string(),
        "native_retention".to_string(),
    ]);
    let required_run = yaml_path(required_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    selector_valid
        && native_valid
        && required_needs == expected_required_needs
        && yaml_path(ci, &["jobs", "required", "if"]).and_then(YamlValue::as_str)
            == Some("${{ always() }}")
        && yaml_path(required_step, &["name"]).and_then(YamlValue::as_str)
            == Some("Require current mode and mandatory jobs")
        && yaml_path(required_step, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(required_step, &["env", "RESULTS"]).and_then(YamlValue::as_str)
            == Some("${{ toJSON(needs) }}")
        && yaml_path(required_step, &["env", "DECISION"]).and_then(YamlValue::as_str)
            == Some("${{ needs.classify.outputs.decision }}")
        && yaml_path(required_step, &["env", "REPOSITORY_ID"]).and_then(YamlValue::as_str)
            == Some("${{ github.repository_id }}")
        && yaml_path(required_step, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && required_run.contains("positive_metadata")
        && required_run.contains("git/ref/heads/main")
        && required_run.contains("pulls/$number")
        && required_run.contains("RESULTS")
        && !required_run.contains("echo success")
}
