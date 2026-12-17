use super::*;
pub(super) fn valid(job: &YamlValue) -> bool {
    let retention = yaml_step_by_name(job, "Retain successful crate preflight report")
        .unwrap_or(&YamlValue::Null);
    let report_artifact = yaml_path(retention, &["with", "name"]).and_then(YamlValue::as_str);
    let artifact_path = yaml_path(retention, &["with", "path"]).and_then(YamlValue::as_str);
    yaml_path(retention, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a")
        && report_artifact == Some("${{ steps.preflight.outputs.artifact-name }}")
        && artifact_path == Some("${{ runner.temp }}/${{ steps.preflight.outputs.artifact-name }}/crate-preflight.json")
        && yaml_path(retention, &["with", "if-no-files-found"]).and_then(YamlValue::as_str)
            == Some("error")
        && yaml_path(retention, &["with", "retention-days"]).and_then(YamlValue::as_i64) == Some(7)
        && retention.get("if").is_none()
}
