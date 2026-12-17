use super::*;
pub(super) fn valid(publish_crate: &YamlValue) -> bool {
    let crate_condition = yaml_path(publish_crate, &["if"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(publish_crate, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| {
            needs.contains("crate-preflight") && needs.contains("publish-release-assets")
        })
        && crate_condition.contains("needs.crate-preflight.result == 'success'")
        && crate_condition.contains("needs.publish-release-assets.result == 'success'")
        && crate_condition.contains("needs.release-target.outputs.automatic == 'true'")
}
