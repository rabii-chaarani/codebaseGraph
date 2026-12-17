use super::*;
pub(super) fn valid(native: &YamlValue) -> bool {
    let diagnostics_upload = yaml_step_by_name(
        yaml_path(native, &["jobs", "tests"]).unwrap_or(&YamlValue::Null),
        "Upload native test diagnostics",
    )
    .unwrap_or(&YamlValue::Null);
    yaml_path(diagnostics_upload, &["if"]).and_then(YamlValue::as_str) == Some("always()")
        && yaml_path(diagnostics_upload, &["with", "retention-days"]).and_then(YamlValue::as_i64)
            == Some(3)
}
