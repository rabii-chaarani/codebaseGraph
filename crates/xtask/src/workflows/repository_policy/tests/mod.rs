use super::*;
#[test]
fn repository_job_requires_exact_permissions() {
    let mut ci: YamlValue =
        yaml_serde::from_str(include_str!("../../../../../../.github/workflows/ci.yml")).unwrap();
    let job = &mut ci["jobs"]["repository-policy"];
    assert!(job_valid(job));
    job["permissions"]["issues"] = YamlValue::String("read".into());
    assert!(!job_valid(job));
}
