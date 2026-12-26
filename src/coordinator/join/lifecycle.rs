use super::*;
impl JoinedThread {
    pub(super) fn mark_joined(&self) {
        *self.lock_state() = JoinState::Joined;
        self.completed.notify_all();
    }
    pub(in crate::coordinator) fn new(handle: Option<JoinHandle<()>>) -> Self {
        Self {
            state: Mutex::new(handle.map_or(JoinState::Empty, JoinState::Running)),
            completed: Condvar::new(),
        }
    }
    pub(in crate::coordinator) fn install(&self, handle: JoinHandle<()>) {
        let mut state = self.lock_state();
        assert!(matches!(*state, JoinState::Empty));
        *state = JoinState::Running(handle);
    }
    pub(in crate::coordinator) fn is_running(&self) -> bool {
        match &*self.lock_state() {
            JoinState::Running(handle) => !handle.is_finished(),
            JoinState::Joining(_) => true,
            _ => false,
        }
    }

    pub(super) fn lock_state(&self) -> std::sync::MutexGuard<'_, JoinState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
