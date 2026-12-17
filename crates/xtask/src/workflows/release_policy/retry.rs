use super::*;
pub(super) fn check(publish_crate: &YamlValue, issues: &mut Vec<String>) {
    let publish_step =
        yaml_step_by_name(publish_crate, "Publish crates.io package").unwrap_or(&YamlValue::Null);
    let publish_run = yaml_path(publish_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    if yaml_path(publish_step, &["env", "CRATE_NAME"]).and_then(YamlValue::as_str)
        != Some("codebase-graph")
        || yaml_path(publish_step, &["env", "CRATE_VERSION"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.version }}")
        || publish_run.matches("if version_is_published").count() < 2
        || [
            "https://crates.io/api/v1/crates/$CRATE_NAME/$CRATE_VERSION",
            "max_attempts=4",
            "for (( attempt=1; attempt<=max_attempts; attempt++ ))",
            "sleep_seconds=$((15 * attempt))",
        ]
        .iter()
        .any(|marker| !publish_run.contains(marker))
    {
        issues.push(
            "FAIL: release-publish-retry-missing: crate publication must use bounded, registry-aware retries."
                .to_string(),
        );
    }
}
