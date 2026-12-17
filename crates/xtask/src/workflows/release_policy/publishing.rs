use super::*;

pub(super) fn publishers(release: &YamlValue, issues: &mut Vec<String>) {
    let Some(jobs) = yaml_path(release, &["jobs"]).and_then(YamlValue::as_mapping) else {
        issues.push("FAIL: release-jobs-missing: release workflow jobs are required.".to_string());
        return;
    };
    let publishers: Vec<&YamlValue> = jobs
        .values()
        .filter(|job| yaml_contains_string(job, "gh release upload"))
        .collect();
    if publishers.len() != 1
        || !yaml_contains_string(
            yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null),
            "gh release upload",
        )
    {
        issues.push(
            "FAIL: release-publisher-count: exactly one publish-release-assets job may upload release assets."
                .to_string(),
        );
    }
    permissions(release, issues);
    super::publication::check(release, issues);
}
fn permissions(release: &YamlValue, issues: &mut Vec<String>) {
    if yaml_path(
        release,
        &["jobs", "publish-release-assets", "permissions", "contents"],
    )
    .and_then(YamlValue::as_str)
        != Some("write")
        || yaml_path(
            release,
            &["jobs", "publish-release-assets", "environment", "name"],
        )
        .and_then(YamlValue::as_str)
            != Some("cargo")
    {
        issues.push(
            "FAIL: release-publisher-permissions: the single publisher must use contents: write in cargo."
                .to_string(),
        );
    }
}
