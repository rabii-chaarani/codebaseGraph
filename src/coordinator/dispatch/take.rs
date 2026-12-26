use super::*;
impl ExecutionDispatcher {
    pub(in crate::coordinator) fn take(
        self: &Arc<Self>,
    ) -> Option<(ExecutionJob, MaintenanceExecutionPermit)> {
        let mut s = self.lock();
        loop {
            if let Some(entry) = s.runnable.pop_front() {
                let expired = entry.expired(self.limits);
                if expired {
                    s.stats.abort(true);
                } else {
                    s.stats.wait(entry.queued.elapsed());
                }
                let permit = MaintenanceExecutionPermit {
                    started: (!expired).then(Instant::now),
                    dispatcher: self.clone(),
                };
                drop(s);
                if !expired {
                    return Some((entry.job, permit));
                }
                drop(permit);
                entry.reject();
                s = self.lock();
                continue;
            }
            s = self.wait_for_job(s)?;
        }
    }
}
type StateGuard<'a> = std::sync::MutexGuard<'a, ExecutionDispatchState>;
impl ExecutionDispatcher {
    fn wait_for_job<'a>(&self, s: StateGuard<'a>) -> Option<StateGuard<'a>> {
        (!s.stopping).then(|| self.ready.wait(s).unwrap_or_else(|e| e.into_inner()))
    }
}
