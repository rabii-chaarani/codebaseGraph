use super::*;
pub(super) fn valid(native: &YamlValue) -> bool {
    let upload_step = yaml_step_by_name(
        yaml_path(native, &["jobs", "native"]).unwrap_or(&YamlValue::Null),
        "Upload internal artifact",
    )
    .unwrap_or(&YamlValue::Null);
    let upload_with = yaml_path(upload_step, &["with"]).unwrap_or(&YamlValue::Null);
    yaml_path(upload_step, &["if"]).and_then(YamlValue::as_str) == Some("inputs.upload-artifact")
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
}
