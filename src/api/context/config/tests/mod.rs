use super::*;

#[test]
fn refresh_interval_must_be_positive() {
    let mut config = GraphInstallConfig::default();
    config.refresh.reconcile_interval_ms = 0;
    assert!(read::validate(Path::new("config.json"), &config).is_err());
}
