use super::*;
impl ExecutionDispatcher {
    pub(super) fn try_reserve(&self) -> Option<std::sync::MutexGuard<'_, ExecutionDispatchState>> {
        let mut state = self.lock();
        if state.stopping || state.active != 0 || !state.waiting.is_empty() {
            return None;
        }
        state.active = 1;
        state.exclusive = true;
        self.active_snapshot.store(true, Ordering::Release);
        Some(state)
    }
    pub(super) fn finish_one(&self, started: Option<Instant>) {
        let mut state = self.lock();
        if let Some(start) = started {
            state.stats.finish(start.elapsed());
        }
        state.active -= 1;
        if state.active == 0 {
            state.exclusive = false;
        }
        state.promote(self.limits);
        self.active_snapshot
            .store(state.active != 0, Ordering::Release);
        self.ready.notify_all();
    }
    pub(in crate::coordinator) fn stop_admission(&self) {
        let mut s = self.lock();
        s.stopping = true;
        s.waiting.clear();
        s.bytes = 0;
        s.active -= s.runnable.len();
        s.runnable.clear();
        self.active_snapshot.store(s.active != 0, Ordering::Release);
        self.ready.notify_all();
    }
    #[cfg(test)]
    pub(in crate::coordinator) fn active(&self) -> bool {
        self.active_snapshot.load(Ordering::Acquire)
    }
}
