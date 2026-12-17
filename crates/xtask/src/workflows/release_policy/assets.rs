use super::*;

pub(super) fn recheck(release: &YamlValue, issues: &mut Vec<String>) {
    let publisher =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    let recheck = yaml_step_by_id(publisher, "verified").unwrap_or(&YamlValue::Null);
    if yaml_path(recheck, &["uses"]).and_then(YamlValue::as_str)
        != Some("./.github/actions/verified-release")
        || yaml_path(recheck, &["with", "require-release"]).and_then(YamlValue::as_str)
            != Some("true")
        || yaml_path(recheck, &["with", "expected-sha"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.source-sha }}")
        || yaml_path(recheck, &["with", "ci-run-id"]).and_then(YamlValue::as_str)
            != Some("${{ needs.release-target.outputs.ci-run-id }}")
    {
        issues.push("FAIL: release-publication-revalidation-missing: recheck exact CI and release identity before mutation.".into());
    }
}
pub(super) fn creation(release: &YamlValue, issues: &mut Vec<String>) {
    let publisher =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    let create = yaml_step_by_name(publisher, "Create only the verified release")
        .unwrap_or(&YamlValue::Null);
    for marker in [
        "tag_sha",
        "SOURCE_SHA",
        "VERIFIED_PR",
        "RELEASE_PR",
        "target_commitish: .source_sha",
        "git/refs",
        "make_latest",
    ] {
        if !yaml_contains_string(create, marker) {
            issues.push(format!(
                "FAIL: release-exact-publisher-missing: creation must preserve {marker}."
            ));
        }
    }
}
