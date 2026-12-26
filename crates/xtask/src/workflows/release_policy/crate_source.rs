use super::*;
pub(super) fn check(release: &YamlValue, issues: &mut Vec<String>) {
    let crate_job = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    for marker in [
        "always()",
        "needs.publish-release-assets.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ] {
        if !yaml_path(crate_job, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-publication-gate-missing: crate job requires {marker}."
            ));
        }
    }
}
