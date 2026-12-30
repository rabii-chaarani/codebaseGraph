use super::*;
fn set_timeout(conn: &Connection<'_>, end: Instant) {
    conn.set_query_timeout(
        end.saturating_duration_since(Instant::now())
            .as_millis()
            .max(1) as u64,
    );
}
pub(in crate::api::graph_read) fn run<T>(
    conn: &Connection<'_>,
    f: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let Some(budget) = CURRENT.with_borrow(Clone::clone) else {
        return f();
    };
    if budget.stopped() {
        return Err("read cancelled".into());
    }
    if let Some(end) = budget.deadline {
        set_timeout(conn, end);
    }
    monitor(
        budget,
        || {
            let _ = conn.interrupt();
        },
        f,
    )
}
