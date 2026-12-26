use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
thread_local! {static CALL:RefCell<Option<Arc<AtomicBool>>>=const{RefCell::new(None)};}
mod signal;
pub(crate) struct Scope(Option<Arc<AtomicBool>>);
impl Drop for Scope {
    fn drop(&mut self) {
        CALL.replace(self.0.take());
    }
}
pub(crate) fn enter(token: Arc<AtomicBool>) -> Scope {
    Scope(CALL.replace(Some(token)))
}
pub(crate) fn check() -> Result<(), String> {
    if CALL.with_borrow(|flag| flag.as_ref().is_some_and(|f| f.load(Ordering::Acquire))) {
        Err("request cancelled".into())
    } else {
        Ok(())
    }
}
pub(crate) use signal::Signal;
impl Drop for Signal {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
