use super::*;
impl ExecutionDispatcher {
    #[cfg(test)]
    pub(in crate::coordinator) fn idle(&self) -> bool {
        let s = self.lock();
        s.active == 0 && s.waiting.is_empty() && s.runnable.is_empty()
    }
    pub(in crate::coordinator) fn expire(&self) {
        let mut state = self.lock();
        if state.waiting.is_empty() {
            return;
        }
        let mut expired = Vec::new();
        for _ in 0..state.waiting.len() {
            let entry = state.waiting.pop_front().unwrap();
            let timeout = entry.expired(self.limits);
            if timeout || entry.disconnected() {
                state.stats.abort(timeout);
                state.bytes -= entry.bytes;
                expired.push(entry);
            } else {
                state.waiting.push_back(entry);
            }
        }
        state.promote(self.limits);
        drop(state);
        for entry in expired {
            entry.reject();
        }
        self.ready.notify_all();
    }
}
