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
    std::thread::scope(|scope| {
        let (done, rx) = mpsc::channel::<()>();
        scope.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(10))
            {
                if budget.stopped() {
                    let _ = conn.interrupt();
                }
            }
        });
        let result = f();
        drop(done);
        result
    })
}
impl Budget {
    fn stopped(&self) -> bool {
        self.deadline.is_some_and(|end| Instant::now() >= end)
            || match self.peer.peek(&mut [0]) {
                Ok(n) => n == 0,
                Err(e) => !matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                ),
            }
    }
}
