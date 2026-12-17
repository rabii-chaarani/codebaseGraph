use super::*;
pub(super) fn valid(release: &YamlValue) -> bool {
    let finalize = yaml_path(release, &["jobs", "finalize-release"]).unwrap_or(&YamlValue::Null);
    yaml_path(finalize, &["needs"])
        .and_then(yaml_string_set)
        .is_some_and(|needs| {
            needs.contains("publish-crate") && needs.contains("publish-release-assets")
        })
        && yaml_path(finalize, &["if"])
            .and_then(YamlValue::as_str)
            .is_some_and(|condition| {
                condition.contains("needs.publish-crate.result == 'success'")
                    && condition.contains("needs.publish-release-assets.result == 'success'")
            })
}
