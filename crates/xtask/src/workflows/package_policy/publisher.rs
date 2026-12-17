use super::*;
pub(super) fn valid(publish_assets: &YamlValue) -> bool {
    let publisher_condition = yaml_path(publish_assets, &["if"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(publish_assets, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| needs.contains("crate-preflight"))
        && publisher_condition.contains("needs.crate-preflight.result == 'success'")
        && publisher_condition.contains("needs.release-target.outputs.automatic == 'true'")
        && publisher_condition.contains("needs.crate-preflight.result == 'skipped'")
        && publisher_condition.contains("needs.release-target.outputs.automatic == 'false'")
        && download::valid(publish_assets)
        && assets::valid(publish_assets)
}
