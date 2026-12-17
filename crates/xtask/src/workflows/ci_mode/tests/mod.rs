use super::*;
#[test]
fn workflow_mode_contract() {
    let mut ci: YamlValue =
        yaml_serde::from_str(include_str!("../../../../../../.github/workflows/ci.yml")).unwrap();
    let job = &mut ci["jobs"]["classify"];
    assert!(identity::valid(job));
    job["steps"] = YamlValue::Null;
    assert!(!identity::valid(job));
}
