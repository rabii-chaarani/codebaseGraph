use super::*;

#[test]
fn capacity_boundary_does_not_gate_the_build() {
    for (free, low) in [(999, true), (1000, false), (1001, false)] {
        let message = diagnostic("database", Some(free), Some(1000));
        assert_eq!(message.is_some(), low);
        if let Some(message) = message {
            for part in [
                "database",
                "999",
                "1000",
                "previous",
                "temporary",
                "unknown",
            ] {
                assert!(message.contains(part), "{message}");
            }
        }
    }
}

#[test]
fn missing_capacity_history_or_volume_is_explicit() {
    for (available, prior) in [(None, Some(1024)), (Some(1024), None), (None, None)] {
        let message = diagnostic("staging", available, prior).unwrap();
        assert!(message.contains("unknown"));
        assert!(!message.contains("low space"));
        assert!(!message.contains("=0"));
    }
}

#[test]
fn output_is_counted_once_per_volume_without_overflow() {
    let parts = [(1, 1, 7), (1, 2, 9), (1, 2, 9), (2, 1, 30)];
    assert_eq!(estimate(1, &parts), Some(16));
    assert_eq!(estimate(2, &parts), Some(30));
    assert_eq!(estimate(3, &parts), None);
    assert_eq!(estimate(1, &[(1, 1, u64::MAX), (1, 2, 1)]), None);
    assert_eq!(estimate(1, &[]), None);
}
