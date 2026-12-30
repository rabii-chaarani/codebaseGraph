use super::*;
use serde_json::json;

#[test]
fn selected_output_format_presents_typed_or_block_response() {
    let payload = json!({"mode":"changed","would_rebuild":["a.rs"]});
    let typed = present_operation_response(
        OperationResponse::from_payload("plan", OutputFormat::Typed, payload.clone()),
        OutputFormat::Typed,
    );
    assert_eq!(typed.payload, payload);
    assert_eq!(typed.output_format, OutputFormat::Typed);

    let block = present_operation_response(
        OperationResponse::from_payload("plan", OutputFormat::Typed, payload.clone()),
        OutputFormat::Block,
    );
    assert_eq!(block.output_format, OutputFormat::Block);
    assert_eq!(block.payload["structured"], payload);
    assert!(block.payload["text"]
        .as_str()
        .expect("block text should be present")
        .starts_with("plan mode=changed"));
}

mod maintenance_tests;
