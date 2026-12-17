#[test]
fn notifications_do_not_satisfy_required_smoke_responses() {
    let stdout = r#"{"jsonrpc":"2.0","method":"progress","params":{}}"#;
    let error = super::mcp::validate(stdout, b"diagnostic").unwrap_err();
    assert!(error.contains("initialize response id 1"));
    assert!(error.contains("diagnostic"));
}
#[test]
fn smoke_search_needs_nonempty_results() {
    for response in [r#"{}"#, r#"{"results":[]}"#, r#"{"results":true}"#] {
        assert!(super::extensions::verify_results(response.as_bytes()).is_err());
    }
    assert!(super::extensions::verify_results(br#"{"results":[{}]}"#).is_ok());
}
