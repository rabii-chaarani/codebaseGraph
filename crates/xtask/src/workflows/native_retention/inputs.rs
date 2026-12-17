use super::*;
pub(super) fn valid(native: &YamlValue) -> bool {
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
    yaml_path(upload_input, &["required"]).and_then(YamlValue::as_bool) == Some(true)
        && yaml_path(upload_input, &["type"]).and_then(YamlValue::as_str) == Some("boolean")
        && yaml_path(retention_input, &["required"]).and_then(YamlValue::as_bool) == Some(true)
        && yaml_path(retention_input, &["type"]).and_then(YamlValue::as_str) == Some("number")
}
