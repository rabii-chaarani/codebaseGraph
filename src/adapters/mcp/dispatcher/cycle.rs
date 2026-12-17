use super::*;
impl Dispatcher {
    pub(super) fn run(
        &mut self,
        listener: TcpListener,
        options: &McpHttpOptions,
        max_requests: Option<usize>,
        control: &mut Control,
        worker: &ExecutionWorker,
    ) -> Result<(), String> {
        loop {
            let now = Instant::now();
            self.drain(worker, now);
            let mut progress = false;
            if !self.stopping(max_requests) {
                progress = self.accept(&listener)?;
            }
            let (read, ids) = self.read_ready(now);
            progress |= read;
            for id in ids {
                self.dispatch(id, options, control, worker);
            }
            progress |= self.flush(worker);
            if self.done(max_requests) {
                return Ok(());
            }
            if !progress {
                thread::sleep(POLL_INTERVAL);
            }
        }
    }
    fn drain(&mut self, worker: &ExecutionWorker, now: Instant) {
        self.deadline_expirations = self
            .deadline_expirations
            .saturating_add(drain_worker_results(
                &worker.receiver,
                &mut self.connections,
                &mut self.active_job,
                now,
            ));
    }
    fn flush(&mut self, worker: &ExecutionWorker) -> bool {
        let written = writer::flush(
            &mut self.connections,
            &mut self.deadline_expirations,
            Instant::now(),
        );
        self.connections.retain(|c| !c.close);
        self.drain(worker, Instant::now());
        written
    }
}
