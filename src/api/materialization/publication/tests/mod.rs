use super::*;

#[test]
fn retirement_failure_marks_direct_pending() {
    let mut r = NativeSyntaxMaterializationResponse::default();
    completion::direct(&mut r, Some("retry".into()));
    assert!(r.cleanup_pending);
    assert_eq!(r.pending_runs, 0);
    assert_eq!(r.storage_format, "direct");
    assert_eq!(r.maintenance.unwrap().errors, ["retry"]);
}

#[test]
fn deferred_recovery_keeps_maintenance_pending() {
    let mut j = ManagedJanitorReport {
        observation_complete: true,
        ..Default::default()
    };
    status::defer(&mut j);
    assert!(!j.observation_complete);
    assert!(j.pending);
    assert_eq!(j.deferred_reason, Some("managed_recovery_deferred"));
}

#[test]
fn unbound_publication_requires_no_identity() {
    assert!(preflight::check_identity(None).is_ok());
}
