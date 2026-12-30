#[test]
fn workflow_forbidden_tools_are_reported_in_policy_order() {
    let mut issues = Vec::new();
    super::loader::check_tools("example", "scripts/tool python run", &mut issues);
    assert_eq!(issues.len(), 2);
    assert!(issues[0].contains("python "));
    assert!(issues[1].contains("scripts/"));
}

#[test]
fn advisory_scan_runs_unconditionally_without_dependency_exceptions() {
    let ci: super::YamlValue =
        yaml_serde::from_str(include_str!("../../../../../.github/workflows/ci.yml")).unwrap();
    let job = &ci["jobs"]["supply-chain"];
    let scan = super::yaml_step_by_name(job, "Run Rust advisory scan").unwrap();
    assert!(scan.get("if").is_none());
    assert_eq!(scan["run"].as_str().unwrap().trim(), "cargo audit");
}
