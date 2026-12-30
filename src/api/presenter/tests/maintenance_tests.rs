use super::*;
use crate::protocol::{MaintenanceAttempt, MaintenanceInventoryStatus, MaintenanceSummary};

#[test]
fn maintenance_block_preserves_nulls_and_complete_structured_summary() {
    let summary = MaintenanceSummary {
        inventory_status: Some(MaintenanceInventoryStatus::Busy),
        reasons: vec!["writer_in_use".into()],
        errors: vec!["fixture permission failure".into()],
        running: true,
        last_attempt: Some(MaintenanceAttempt {
            started_at_unix_ms: 42,
            finished_at_unix_ms: None,
            status: None,
            attempted_entries: None,
            deleted_entries: None,
            reclaimed_allocated_bytes: None,
            continuation_phase: None,
        }),
        ..MaintenanceSummary::default()
    };
    let payload = serde_json::json!({"ok": true, "cleanup_pending": true, "maintenance": summary});
    let block = present_operation_response(
        OperationResponse::from_payload("materialize", OutputFormat::Typed, payload.clone()),
        OutputFormat::Block,
    );
    assert_eq!(block.payload["structured"], payload);
    let text = block.payload["text"].as_str().unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(text).unwrap(),
        payload
    );
}
