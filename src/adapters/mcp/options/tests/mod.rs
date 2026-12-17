use super::*;
#[test]
fn endpoint_requires_an_absolute_path() {
    assert_eq!(
        http_values::endpoint("mcp").unwrap_err(),
        "--path must start with /"
    );
    assert_eq!(http_values::endpoint("/mcp").unwrap(), "/mcp");
}
