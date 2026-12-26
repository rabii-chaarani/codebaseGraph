use super::*;
fn distribution(samples: &VecDeque<u64>) -> Value {
    let mut v = Vec::from(samples.clone());
    v.sort_unstable();
    let at = |p: usize| {
        v.get((v.len() * p).div_ceil(100).saturating_sub(1))
            .copied()
    };
    json!({"p50":at(50),"p95":at(95)})
}
impl ExecutionDispatcher {
    pub(in crate::coordinator) fn record_abort(&self, timeout: bool) {
        self.lock().stats.abort(timeout);
    }
    pub(in crate::coordinator) fn report(&self) -> Value {
        let s = self.lock();
        let stats = &s.stats;
        json!({"limits":self.limits,"active":s.active,"exclusive":s.exclusive,"queued":s.waiting.len(),"queued_bytes":s.bytes,
 "live_handles":self.pool.live(),"completed":stats.completed,"rejected":stats.rejected,"expired":stats.expired,"cancelled":stats.cancelled,
 "queue_wait_ms":distribution(&stats.wait),"execution_ms":distribution(&stats.work)})
    }
}
