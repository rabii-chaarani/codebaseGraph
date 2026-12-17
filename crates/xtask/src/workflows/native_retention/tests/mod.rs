use super::*;
#[test]
fn workflow_retention_contract() {
    let mut ci: YamlValue =
        yaml_serde::from_str(include_str!("../../../../../../.github/workflows/ci.yml")).unwrap();
    assert!(selector::valid(&ci));
    ci["jobs"]["native_retention"]["if"] = YamlValue::String("always()".into());
    assert!(!selector::valid(&ci));
}
