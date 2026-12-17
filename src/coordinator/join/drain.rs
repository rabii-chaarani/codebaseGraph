use super::*;
impl JoinedThread {
    /// False means the target is the calling thread, never completed drain.
    pub(in crate::coordinator) fn join(&self) -> bool {
        let handle = {
            let mut state = self.lock_state();
            loop {
                if state.targets_current_thread() {
                    return false;
                }
                match &*state {
                    JoinState::Empty | JoinState::Joined => return true,
                    JoinState::Running(handle) => {
                        let target = handle.thread().id();
                        let JoinState::Running(handle) =
                            std::mem::replace(&mut *state, JoinState::Joining(target))
                        else {
                            unreachable!()
                        };
                        break handle;
                    }
                    JoinState::Joining(_) => {
                        state = self
                            .completed
                            .wait(state)
                            .unwrap_or_else(|e| e.into_inner())
                    }
                }
            }
        };
        self.finish_join(handle);
        true
    }
    fn finish_join(&self, handle: JoinHandle<()>) {
        // First local, last to drop, including if a join panic payload panics.
        // Concurrent drainers cannot pass until all join-owned disposal ends.
        let _completion = JoinCompletion(self);
        let result = handle.join();
        drop(result);
    }
}
