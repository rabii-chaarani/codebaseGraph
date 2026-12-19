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
mod native;
pub(in crate::api::graph_read) use native::run;
