use super::*;
use std::{
    net::TcpStream,
    sync::mpsc,
    time::{Duration, Instant},
};
struct Budget {
    deadline: Option<Instant>,
    peer: TcpStream,
}
thread_local! {static CURRENT:RefCell<Option<Arc<Budget>>>=const{RefCell::new(None)};}
pub(crate) struct Guard(Option<Arc<Budget>>);
impl Drop for Guard {
    fn drop(&mut self) {
        CURRENT.replace(self.0.take());
    }
}
pub(crate) fn install(deadline: Option<Instant>, peer: TcpStream) -> Guard {
    Guard(CURRENT.replace(Some(Arc::new(Budget { deadline, peer }))))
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
        conn.set_query_timeout(
            end.saturating_duration_since(Instant::now())
                .as_millis()
                .max(1) as u64,
        );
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
