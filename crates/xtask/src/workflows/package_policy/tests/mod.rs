use super::*;
#[test]
fn workflow_package_contract() {
    let mut ci: YamlValue = yaml_serde::from_str(include_str!(
        "../../../../../../.github/workflows/release.yml"
    ))
    .unwrap();
    let job = &mut ci["jobs"]["crate-preflight"];
    assert!(outputs::valid(job));
    job["outputs"]["unexpected"] = YamlValue::Bool(true);
    assert!(!outputs::valid(job));
}
