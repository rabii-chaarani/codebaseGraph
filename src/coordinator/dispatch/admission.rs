use super::*;
impl ExecutionDispatcher {
    pub(super) fn try_reserve(&self) -> Option<std::sync::MutexGuard<'_, ExecutionDispatchState>> {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if state.stopping || state.active || state.job.is_some() {
            return None;
        }
        state.active = true;
        self.active_snapshot.store(true, Ordering::Release);
        Some(state)
    }
    pub(in crate::coordinator) fn finish_one(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.active = false;
        self.active_snapshot.store(false, Ordering::Release);
        self.ready.notify_all();
    }

    pub(in crate::coordinator) fn stop_admission(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.stopping = true;
        self.ready.notify_all();
    }

    #[cfg(test)]
    pub(in crate::coordinator) fn active(&self) -> bool {
        self.active_snapshot.load(Ordering::Acquire)
    }
}
