#[test]
fn notifications_do_not_satisfy_required_smoke_responses() {
    let stdout = r#"{"jsonrpc":"2.0","method":"progress","params":{}}"#;
    let error = super::mcp::validate(stdout, b"diagnostic").unwrap_err();
    assert!(error.contains("initialize response id 1"));
    assert!(error.contains("diagnostic"));
}
