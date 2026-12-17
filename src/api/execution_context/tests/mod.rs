use super::*;

#[test]
fn elapsed_budget_does_not_restart() {
    let context = ExecutionContext::with_timeout(
        Instant::now() - Duration::from_secs(1),
        Duration::from_millis(900),
    );
    assert_eq!(context.remaining().unwrap_err().code, "deadline_exceeded");
    assert!(ExecutionContext::default().remaining().unwrap().is_none());
}

#[test]
fn exact_deadline_is_expired() {
    let now = Instant::now();
    let budget = ExecutionContext::with_timeout(now, Duration::from_secs(1));
    assert_eq!(
        budget.remaining_at(now).unwrap(),
        Some(Duration::from_secs(1))
    );
    assert_eq!(
        budget
            .remaining_at(now + Duration::from_secs(1))
            .unwrap_err()
            .code,
        "deadline_exceeded"
    );
}
