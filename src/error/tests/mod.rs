use super::*;

#[test]
fn source_change_failure_has_a_stable_machine_readable_message() {
    let error = NativeError::SourceChanged {
        path: "src/lib.rs".to_string(),
    };
    let value: serde_json::Value = serde_json::from_str(&error.to_string()).unwrap();

    assert_eq!(value["error"], "source_changed");
    assert_eq!(value["path"], "src/lib.rs");
}
#[test]
fn source_change_escapes_path_as_json() {
    let path = "a\"b\nc";
    assert_eq!(
        display::source_change(path),
        serde_json::json!({"error":"source_changed","path":path})
    );
    assert_eq!(
        NativeError::SourceChanged { path: path.into() }.to_string(),
        display::source_change(path).to_string()
    );
}
