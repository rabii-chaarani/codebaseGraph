use super::*;
impl ExecutionDispatcher {
    pub(in crate::coordinator) fn try_submit(
        &self,
        job: ExecutionJob,
    ) -> Result<(), Box<ExecutionJob>> {
        let entry = Entry::new(job);
        let mut state = self.lock();
        state.schedule(entry, self.limits)?;
        self.active_snapshot.store(true, Ordering::Release);
        self.ready.notify_all();
        Ok(())
    }
    pub(in crate::coordinator) fn take(
        self: &Arc<Self>,
    ) -> Option<(ExecutionJob, MaintenanceExecutionPermit)> {
        let mut s = self.lock();
        loop {
            if let Some(entry) = s.runnable.pop_front() {
                let permit = MaintenanceExecutionPermit {
                    dispatcher: self.clone(),
                };
                drop(s);
                if !entry.expired(self.limits) {
                    return Some((entry.job, permit));
                }
                drop(permit);
                entry.reject();
                s = self.lock();
                continue;
            }
            if s.stopping {
                return None;
            }
            s = self.ready.wait(s).unwrap_or_else(|e| e.into_inner());
        }
    }
}
impl Entry {
    fn reject(self) {
        let job = self.job;
        let registry = job._connection.registry.clone();
        registry.send_response(job.stream, super::super::server::busy(), job._connection);
    }
}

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
            if entry.expired(self.limits) || entry.disconnected() {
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
impl Entry {
    fn disconnected(&self) -> bool {
        match self.job.stream.peek(&mut [0]) {
            Ok(n) => n == 0,
            Err(e) => !matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
            ),
        }
    }
}
