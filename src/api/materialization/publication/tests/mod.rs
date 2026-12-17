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
