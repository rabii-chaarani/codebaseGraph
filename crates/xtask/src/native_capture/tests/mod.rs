use serde_json::Value;
use std::path::Path;
#[test]
fn malformed_compiler_messages_are_drained_and_first_error_is_retained() {
    let mut input = &b"broken\n{}\n[\n"[..];
    let error = super::messages::collect(&mut input, Path::new(".")).unwrap_err();
    assert!(input.is_empty());
    let first = serde_json::from_str::<Value>("broken").unwrap_err();
    assert_eq!(
        error,
        format!("invalid native-test compiler message: {first}")
    );
}
