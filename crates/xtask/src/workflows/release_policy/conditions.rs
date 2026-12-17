use super::*;
pub(super) fn check(release: &YamlValue, issues: &mut Vec<String>) {
    let publisher =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    for marker in [
        "always()",
        "needs.validate-artifacts.result == 'success'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ] {
        if !yaml_path(publisher, &["if"]).is_some_and(|v| yaml_contains_string(v, marker)) {
            issues.push(format!(
                "FAIL: release-publication-gate-missing: publisher requires {marker}."
            ));
        }
    }
}
