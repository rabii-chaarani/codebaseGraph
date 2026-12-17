use super::*;
pub(super) fn valid(publish_assets: &YamlValue) -> bool {
    yaml_path(publish_assets, &["steps"])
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
}
