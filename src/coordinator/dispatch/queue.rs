use super::*;
impl ExecutionDispatcher {
    pub(in crate::coordinator) fn try_submit(
        &self,
        job: ExecutionJob,
    ) -> Result<(), Box<ExecutionJob>> {
        let entry = Entry::new(job);
        let mut state = self.lock();
        state
            .schedule(entry, self.limits)
            .inspect_err(|_| state.stats.rejected += 1)?;
        self.active_snapshot.store(true, Ordering::Release);
        self.ready.notify_all();
        Ok(())
    }
}
impl ExecutionDispatchState {
    pub(super) fn available(&self, entry: &Entry, limits: QueryExecution) -> bool {
        self.active == 0
            || (!self.exclusive && entry.shared() && self.active < limits.max_concurrent_reads)
    }
    pub(super) fn admit(&mut self, entry: Entry) {
        self.active += 1;
        self.exclusive = !entry.shared();
        self.runnable.push_back(entry);
    }
}
