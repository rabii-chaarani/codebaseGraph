use super::*;
pub(super) fn valid(checkout: &YamlValue) -> bool {
    yaml_path(checkout, &["uses"]).and_then(YamlValue::as_str)
        == Some("actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10")
        && yaml_path(checkout, &["with", "ref"]).and_then(YamlValue::as_str)
            == Some("${{ github.sha }}")
        && yaml_path(checkout, &["with", "persist-credentials"]).and_then(YamlValue::as_bool)
            == Some(false)
        && checkout.get("if").is_none()
}
