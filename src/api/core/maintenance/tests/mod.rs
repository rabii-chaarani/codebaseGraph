use super::*;

#[test]
fn native_errors_precede_controller_errors() {
    let mut previous = serde_json::json!({"errors":["old"]});
    let mut current = serde_json::json!({"errors":["new"]});
    projection::merge(&mut previous, &mut current);
    assert_eq!(current["errors"], serde_json::json!(["old", "new"]));
}
