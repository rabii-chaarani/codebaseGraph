use super::*;

#[test]
fn refresh_interval_must_be_positive() {
    let mut config = GraphInstallConfig::default();
    config.refresh.reconcile_interval_ms = 0;
    assert!(read::validate(Path::new("config.json"), &config).is_err());
}

#[test]
fn invalid_execution_limits_are_rejected() {
    for limits in [
        r#"{"max_concurrent_reads":0}"#,
        r#"{"max_queued_requests":128}"#,
        r#"{"threads_per_read":0}"#,
    ] {
        let data = format!(r#"{{"query_execution":{limits}}}"#);
        assert!(serde_json::from_str::<GraphInstallConfig>(&data).is_err());
    }
}
