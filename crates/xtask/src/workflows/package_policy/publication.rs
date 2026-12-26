use super::*;
pub(super) fn valid(publish_crate: &YamlValue) -> bool {
    let publish_crate_step =
        yaml_step_by_name(publish_crate, "Publish crates.io package").unwrap_or(&YamlValue::Null);
    let publish_crate_run = yaml_path(publish_crate_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    yaml_path(
        yaml_step_by_name(publish_crate, "Download exact crate preflight report")
            .unwrap_or(&YamlValue::Null),
        &["with", "name"],
    )
    .and_then(YamlValue::as_str)
        == Some("${{ needs.crate-preflight.outputs.artifact-name }}")
        && yaml_path(publish_crate_step, &["env", "PREFLIGHT_RESULT"]).and_then(YamlValue::as_str)
            == Some("${{ needs.crate-preflight.result }}")
        && publish_crate_run.contains("\"$PREFLIGHT_RUN_ID\" == \"$GITHUB_RUN_ID\"")
        && publish_crate_run.contains("git rev-parse HEAD")
        && publish_crate_run.contains("cargo publish --locked")
}
