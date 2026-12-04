use super::*;

#[test]
fn unobserved_maintenance_keeps_all_measurements_unknown() {
    let value = serde_json::to_value(MaintenanceSummary::default()).unwrap();
    assert_eq!(
        value["reasons"],
        serde_json::json!(["maintenance_not_observed"])
    );
    assert!(value["observed_at_unix_ms"].is_null());
    assert!(value["inventory_status"].is_null());
    assert!(value["last_attempt"].is_null());
    assert_eq!(value["measurement_complete"], false);
    assert_eq!(value["observation_complete"], false);
    let bytes = value["bytes"].as_object().unwrap();
    for (name, bucket) in bytes {
        if name == "by_category" {
            assert_eq!(bucket.as_object().unwrap().len(), 10);
            for bucket in bucket.as_object().unwrap().values() {
                assert!(bucket["logical_bytes"].is_null());
                assert!(bucket["allocated_bytes"].is_null());
            }
        } else {
            assert!(bucket["logical_bytes"].is_null());
            assert!(bucket["allocated_bytes"].is_null());
        }
    }
}

#[test]
fn running_attempt_does_not_require_fabricated_metrics() {
    let summary = MaintenanceSummary {
        running: true,
        observed_at_unix_ms: Some(100),
        observation_age_ms: Some(200),
        last_attempt: Some(MaintenanceAttempt {
            started_at_unix_ms: 300,
            finished_at_unix_ms: None,
            status: None,
            attempted_entries: None,
            deleted_entries: None,
            reclaimed_allocated_bytes: None,
            continuation_phase: None,
        }),
        ..MaintenanceSummary::default()
    };
    let value = serde_json::to_value(&summary).unwrap();
    for field in [
        "finished_at_unix_ms",
        "status",
        "attempted_entries",
        "deleted_entries",
        "reclaimed_allocated_bytes",
    ] {
        assert!(value["last_attempt"][field].is_null(), "{field}");
    }
    assert_eq!(value["observed_at_unix_ms"], 100);
    assert_eq!(value["last_attempt"]["started_at_unix_ms"], 300);
    assert_eq!(
        serde_json::from_value::<MaintenanceSummary>(value).unwrap(),
        summary
    );
}

#[test]
fn partial_measurements_and_deferred_outcomes_round_trip_without_zero_fill() {
    let summary = MaintenanceSummary {
        inventory_status: Some(MaintenanceInventoryStatus::Partial),
        bytes: MaintenanceBytes {
            by_category: MaintenanceCategoryBytes {
                active_cache: MaintenanceByteBucket {
                    logical_bytes: Some(4096),
                    ..Default::default()
                },
                ..Default::default()
            },
            deferred: MaintenanceByteBucket {
                logical_bytes: Some(8192),
                ..Default::default()
            },
            ..Default::default()
        },
        reasons: vec!["writer_in_use".into()],
        errors: vec!["fixture permission failure".into()],
        last_attempt: Some(MaintenanceAttempt {
            started_at_unix_ms: 100,
            finished_at_unix_ms: Some(200),
            status: Some(MaintenanceAttemptStatus::Deferred),
            attempted_entries: Some(1),
            deleted_entries: Some(0),
            reclaimed_allocated_bytes: None,
            continuation_phase: Some("validation_pending".into()),
        }),
        ..MaintenanceSummary::default()
    };
    let value = serde_json::to_value(&summary).unwrap();
    assert_eq!(value["inventory_status"], "partial");
    assert_eq!(value["last_attempt"]["status"], "deferred");
    assert!(value["bytes"]["deferred"]["allocated_bytes"].is_null());
    assert_eq!(
        serde_json::from_value::<MaintenanceSummary>(value).unwrap(),
        summary
    );
}
