use super::*;
impl Entry {
    pub(super) fn new(job: ExecutionJob) -> Self {
        let bytes = serde_json::to_vec(&job.invocation).map_or(usize::MAX, |v| {
            v.len().saturating_add(job.operation_id.len())
        });
        Self {
            job,
            bytes,
            queued: Instant::now(),
        }
    }
    fn shared(&self) -> bool {
        shared_read(&self.job.operation_id)
    }
    pub(super) fn expired(&self, limits: QueryExecution) -> bool {
        self.queued.elapsed() >= Duration::from_millis(limits.queue_timeout_ms)
            || self.job.context.remaining().is_err()
    }
}
impl ExecutionDispatchState {
    fn available(&self, entry: &Entry, limits: QueryExecution) -> bool {
        self.active == 0
            || (!self.exclusive && entry.shared() && self.active < limits.max_concurrent_reads)
    }
    fn admit(&mut self, entry: Entry) {
        self.active += 1;
        self.exclusive = !entry.shared();
        self.runnable.push_back(entry);
    }
    pub(super) fn schedule(
        &mut self,
        entry: Entry,
        limits: QueryExecution,
    ) -> Result<(), Box<ExecutionJob>> {
        if self.stopping {
            return Err(Box::new(entry.job));
        }
        if self.waiting.is_empty() && self.available(&entry, limits) {
            self.admit(entry);
        } else {
            if self.waiting.len() >= limits.max_queued_requests
                || entry.bytes > limits.max_queued_bytes.saturating_sub(self.bytes)
            {
                return Err(Box::new(entry.job));
            }
            self.bytes += entry.bytes;
            self.waiting.push_back(entry);
        }
        Ok(())
    }
    pub(super) fn promote(&mut self, limits: QueryExecution) {
        while self
            .waiting
            .front()
            .is_some_and(|e| self.available(e, limits))
        {
            let entry = self.waiting.pop_front().unwrap();
            self.bytes -= entry.bytes;
            self.admit(entry);
        }
    }
}
