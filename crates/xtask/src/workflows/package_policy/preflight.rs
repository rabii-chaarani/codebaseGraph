use super::*;
pub(super) fn valid(preflight: &YamlValue) -> bool {
    yaml_path(preflight, &["name"]).and_then(YamlValue::as_str)
        == Some("Verify exact-source package and size")
        && yaml_path(preflight, &["shell"]).and_then(YamlValue::as_str) == Some("bash")
        && yaml_path(preflight, &["env", "SOURCE_SHA"]).and_then(YamlValue::as_str)
            == Some("${{ needs.release-target.outputs.source-sha }}")
        && yaml_path(preflight, &["env", "RELEASE_TAG"]).and_then(YamlValue::as_str)
            == Some("${{ needs.release-target.outputs.tag-name }}")
        && preflight.get("continue-on-error").is_none()
        && preflight.get("if").is_none()
        && script::valid(preflight)
}
