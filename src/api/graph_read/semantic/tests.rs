use super::*;

#[test]
fn memory_and_time_limits_are_incomplete() {
    let mut budget = Budget::new();
    assert!(!budget.charge(33 << 20));
    assert!(!budget.charge(0));
    let mut expired = Budget::new();
    expired.deadline = std::time::Instant::now();
    assert!(!expired.charge(1));
}

#[test]
fn cancellation_is_an_error() {
    let _guard = crate::api::cancel::enter(std::sync::Arc::new(
        std::sync::atomic::AtomicBool::new(true),
    ));
    assert!(check_cancel().is_err());
}

#[test]
fn every_builtin_has_a_registered_syntax_grammar() {
    for profile in crate::profiles::built_in_profiles() {
        assert!(
            crate::api::syntax_fingerprint(&profile.language).is_ok(),
            "{}",
            profile.language
        );
    }
}
