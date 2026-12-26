use super::*;
#[test]
fn workflow_release_policy_contract() {
    let mut ci: YamlValue = yaml_serde::from_str(include_str!(
        "../../../../../../.github/workflows/release.yml"
    ))
    .unwrap();
    let mut issues = Vec::new();
    trigger::check(&ci, &mut issues);
    assert!(issues.is_empty());
    ci["on"]["workflow_run"]["branches"] = YamlValue::Null;
    trigger::check(&ci, &mut issues);
    assert!(!issues.is_empty());
}
