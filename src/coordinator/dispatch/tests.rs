use super::*;
#[cfg(test)]
#[test]
fn stopped_dispatcher_refuses_reservations() {
    let dispatcher = ExecutionDispatcher::default();
    dispatcher.stop_admission();
    assert!(dispatcher.try_reserve().is_none());
    assert!(!dispatcher.active());
}

#[test]
fn parallel_access_fails_closed() {
    for id in ["health", "query", "search", "context", "change_impact"] {
        assert!(shared_read(id));
    }
    for id in ["build", "refresh", "maintenance", "other", "QUERY"] {
        assert!(!shared_read(id));
    }
}
