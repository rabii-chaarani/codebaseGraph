use super::*;
impl Default for ExecutionDispatcher {
    fn default() -> Self {
        Self::configured(QueryExecution {
            max_concurrent_reads: 1,
            max_queued_requests: 0,
            ..Default::default()
        })
    }
}

impl ExecutionDispatcher {
    pub(in crate::coordinator) fn configured(limits: QueryExecution) -> Self {
        Self {
            state: Mutex::default(),
            ready: Condvar::new(),
            active_snapshot: AtomicBool::new(false),
            limits,
            pool: Arc::new(crate::api::graph_read::session::ReadPool::new(
                limits.threads_per_read,
            )),
        }
    }
    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, ExecutionDispatchState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
