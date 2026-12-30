use std::{cell::RefCell, sync::Arc};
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

fn monitor<T>(budget: Arc<Budget>, interrupt: impl Fn() + Send, f: impl FnOnce() -> T) -> T {
    std::thread::scope(|scope| {
        let (done, rx) = mpsc::channel::<()>();
        scope.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(10))
            {
                if budget.stopped() {
                    interrupt();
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
            || crate::api::peer_disconnected(&self.peer)
    }
}

pub(in crate::api) fn syntax<T>(f: impl FnOnce() -> T) -> T {
    let Some(budget) = CURRENT.with_borrow(Clone::clone) else {
        return f();
    };
    let token = crate::api::cancel::current();
    let _guard = crate::api::cancel::enter(token.clone());
    let interrupt = || token.store(true, std::sync::atomic::Ordering::Release);
    if budget.stopped() {
        interrupt();
    }
    monitor(budget, interrupt, f)
}

#[cfg(test)]
#[test]
fn syntax_interrupts_on_disconnect_and_restores_worker() {
    let (client, peer) = connection();
    peer.set_nonblocking(true).unwrap();
    let guard = install(None, peer);
    syntax(|| {
        crate::api::cancel::check().unwrap();
        drop(client);
        let deadline = Instant::now() + Duration::from_secs(2);
        while crate::api::cancel::check().is_ok() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    drop(guard);
    syntax(crate::api::cancel::check).unwrap();
}

#[cfg(test)]
#[test]
fn closed_peer_and_expired_deadline_stop_syntax_before_execution() {
    for expired in [false, true] {
        let (client, peer) = connection();
        if !expired {
            drop(client);
            assert_eq!(peer.peek(&mut [0]).unwrap(), 0);
        }
        peer.set_nonblocking(true).unwrap();
        let guard = install(expired.then(Instant::now), peer);
        assert!(syntax(crate::api::cancel::check).is_err());
        drop(guard);
        syntax(crate::api::cancel::check).unwrap();
    }
}

#[cfg(test)]
fn connection() -> (TcpStream, TcpStream) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (peer, _) = listener.accept().unwrap();
    (client, peer)
}
