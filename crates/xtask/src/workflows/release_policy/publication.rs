use super::*;
pub(super) fn check(release: &YamlValue, issues: &mut Vec<String>) {
    let publish_crate = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    if !crate_preflight_policy_valid(release)
        || !yaml_contains_string(publish_crate, "cargo publish --locked")
    {
        issues.push(
            "FAIL: release-publish-gate-missing: selected source must pass crate preflight before the ordinary locked crate upload."
                .to_string(),
        );
    }
    retry::check(publish_crate, issues);
}
