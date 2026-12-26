use super::*;
pub(super) fn check(release: &YamlValue, issues: &mut Vec<String>) {
    let select_artifacts =
        yaml_path(release, &["jobs", "select-artifacts"]).unwrap_or(&YamlValue::Null);
    let select_step = yaml_step_by_id(select_artifacts, "select").unwrap_or(&YamlValue::Null);
    if yaml_path(select_step, &["env", "AUTOMATIC"]).and_then(YamlValue::as_str)
        != Some("${{ needs.release-target.outputs.automatic }}")
        || !yaml_path(select_step, &["run"]).is_some_and(|run| {
            yaml_contains_string(run, "\"$AUTOMATIC\" == 'false'")
                && yaml_contains_string(run, "rebuild-if-missing")
        })
    {
        issues.push(
            "FAIL: release-automatic-rebuild: all-target rebuild recovery must remain manual-only."
                .to_string(),
        );
    }
    if yaml_path(release, &["jobs", "rebuild-artifacts", "uses"]).and_then(YamlValue::as_str)
        != Some("./.github/workflows/native.yml")
    {
        issues.push(
            "FAIL: release-recovery-reuse-missing: recovery must call native.yml.".to_string(),
        );
    }
}
