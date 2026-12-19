use super::*;
impl ExecutionDispatchState {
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
