#[test]
fn workflow_forbidden_tools_are_reported_in_policy_order() {
    let mut issues = Vec::new();
    super::loader::check_tools("example", "scripts/tool python run", &mut issues);
    assert_eq!(issues.len(), 2);
    assert!(issues[0].contains("python "));
    assert!(issues[1].contains("scripts/"));
}
