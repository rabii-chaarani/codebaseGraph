use super::*;
impl ExecutionDispatcher {
    pub(in crate::coordinator) fn try_submit(
        &self,
        job: ExecutionJob,
    ) -> Result<(), Box<ExecutionJob>> {
        let Some(mut state) = self.try_reserve() else {
            return Err(Box::new(job));
        };
        state.job = Some(job);
        self.ready.notify_one();
        Ok(())
    }

    pub(in crate::coordinator) fn take(&self) -> Option<ExecutionJob> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            if let Some(job) = state.job.take() {
                return Some(job);
            }
            if state.stopping {
                return None;
            }
            state = self
                .ready
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}
