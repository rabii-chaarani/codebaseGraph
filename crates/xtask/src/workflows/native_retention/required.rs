use super::*;
pub(super) fn valid(ci: &YamlValue) -> bool {
    let required_needs = yaml_path(ci, &["jobs", "required", "needs"])
        .and_then(yaml_string_set)
        .unwrap_or_default();
    let required_step = yaml_step_by_name(
        yaml_path(ci, &["jobs", "required"]).unwrap_or(&YamlValue::Null),
        "Require current mode and mandatory jobs",
    )
    .unwrap_or(&YamlValue::Null);
    let expected_required_needs = BTreeSet::from([
        "classify".to_string(),
        "fmt".to_string(),
        "supply-chain".to_string(),
        "repository-policy".to_string(),
        "clippy".to_string(),
        "publish-dry-run".to_string(),
        "native".to_string(),
        "native_retention".to_string(),
    ]);
    required_needs == expected_required_needs
        && yaml_path(ci, &["jobs", "required", "if"]).and_then(YamlValue::as_str)
            == Some("${{ always() }}")
        && verification::valid(required_step)
}
