use super::*;
pub(super) fn valid(publish_assets: &YamlValue) -> bool {
    let publish_assets_run = yaml_step_by_name(publish_assets, "Create only the verified release")
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(
        yaml_step_by_name(publish_assets, "Create only the verified release")
            .unwrap_or(&YamlValue::Null),
        &["env", "PREFLIGHT_RESULT"],
    )
    .and_then(YamlValue::as_str)
        == Some("${{ needs.crate-preflight.result }}")
        && publish_assets_run.contains("\"$PREFLIGHT_RUN_ID\" == \"$GITHUB_RUN_ID\"")
        && publish_assets_run.contains("crate-preflight-$GITHUB_RUN_ID-$PREFLIGHT_ATTEMPT")
        && publish_assets_run
            .contains(".source_sha == $sha and .version == $version and .tag_name == $tag")
}
