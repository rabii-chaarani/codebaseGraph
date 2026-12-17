use super::*;
pub(super) fn valid(native_job: &YamlValue) -> bool {
    let native_with = yaml_path(native_job, &["with"]).unwrap_or(&YamlValue::Null);
    yaml_path(native_with, &["target"]).and_then(YamlValue::as_str) == Some("${{ matrix.target }}")
        && yaml_path(native_with, &["source-sha"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(native_with, &["run-tests"]).and_then(YamlValue::as_str)
            == Some("${{ matrix.run-tests }}")
        && yaml_path(native_with, &["upload-artifact"]).and_then(YamlValue::as_str)
            == Some("${{ fromJSON(needs.native_retention.outputs.retain) }}")
        && yaml_path(native_with, &["artifact-retention-days"]).and_then(YamlValue::as_i64)
            == Some(90)
}
