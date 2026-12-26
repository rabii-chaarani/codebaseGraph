use std::sync::{Condvar, Mutex};
use std::thread::{self, JoinHandle};

#[derive(Debug)]
pub(super) enum JoinState {
    Empty,
    Running(JoinHandle<()>),
    // Preserve target identity even after another drainer takes the handle.
    Joining(thread::ThreadId),
    Joined,
}

#[derive(Debug)]
pub(super) struct JoinedThread {
    pub(super) state: Mutex<JoinState>,
    completed: Condvar,
}
mod lifecycle;
struct JoinCompletion<'a>(&'a JoinedThread);
impl Drop for JoinCompletion<'_> {
    fn drop(&mut self) {
        self.0.mark_joined();
    }
}

mod drain;
mod identity;
#[cfg(test)]
#[test]
fn self_drain_is_detected_after_handle_transfer() {
    assert!(JoinState::Joining(thread::current().id()).targets_current_thread());
    assert!(!JoinState::Empty.targets_current_thread());
}
