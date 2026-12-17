use super::*;
pub(super) fn valid(job: &YamlValue) -> bool {
    let helper_checkout =
        yaml_step_by_name(job, "Check out immutable workflow helper").unwrap_or(&YamlValue::Null);
    let source_checkout =
        yaml_step_by_name(job, "Check out selected package source").unwrap_or(&YamlValue::Null);
    yaml_path(helper_checkout, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(helper_checkout, &["with", "ref"]).and_then(YamlValue::as_str)
            == Some("${{ github.workflow_sha }}")
        && yaml_path(helper_checkout, &["with", "path"]).and_then(YamlValue::as_str)
            == Some("workflow-helper")
        && yaml_path(helper_checkout, &["with", "persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
        && yaml_path(source_checkout, &["uses"]).and_then(YamlValue::as_str)
            == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(source_checkout, &["with", "ref"]).and_then(YamlValue::as_str) == Some("main")
        && yaml_path(source_checkout, &["with", "fetch-depth"]).and_then(YamlValue::as_i64)
            == Some(0)
        && yaml_path(source_checkout, &["with", "path"]).and_then(YamlValue::as_str)
            == Some("selected-source")
        && yaml_path(source_checkout, &["with", "persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
}
