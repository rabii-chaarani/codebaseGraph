use super::*;

#[test]
fn refresh_rebuild_cannot_be_skipped() {
    let mut response = NativeSyntaxMaterializationResponse::default();
    assert!(refresh::refresh_plan_is_current(&response));
    response.diff.force_rebuild = true;
    assert!(!refresh::refresh_plan_is_current(&response));
}
