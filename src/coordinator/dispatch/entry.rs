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
    pub(super) fn shared(&self) -> bool {
        shared_read(&self.job.operation_id)
    }
    pub(super) fn expired(&self, limits: QueryExecution) -> bool {
        self.queued.elapsed() >= Duration::from_millis(limits.queue_timeout_ms)
            || self.job.context.remaining().is_err()
    }
}
impl Entry {
    pub(super) fn disconnected(&self) -> bool {
        match self.job.stream.peek(&mut [0]) {
            Ok(n) => n == 0,
            Err(e) => !matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
            ),
        }
    }
}
impl Entry {
    pub(super) fn reject(self) {
        let job = self.job;
        let registry = job._connection.registry.clone();
        registry.send_response(job.stream, super::super::server::busy(), job._connection);
    }
}
