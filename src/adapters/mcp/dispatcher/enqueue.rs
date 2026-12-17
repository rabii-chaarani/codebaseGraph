use super::*;
impl Dispatcher {
    pub(super) fn enqueue(
        &mut self,
        index: usize,
        worker: &ExecutionWorker,
        job: ExecutionJob,
        waiting: WaitingJob,
    ) {
        let connection_id = job.connection_id;
        match worker.sender.try_send(WorkerMessage::Execute(job)) {
            Ok(()) => {
                self.active_job = Some(connection_id);
                self.connections[index].waiting_job = Some(waiting);
                self.count();
            }
            Err(TrySendError::Full(WorkerMessage::Execute(job))) => {
                self.respond(index, graph_busy_response(&job.request))
            }
            Err(TrySendError::Disconnected(WorkerMessage::Execute(_))) => self.connections[index]
                .set_response(
                    HttpResponse::json(503, json!({"error":"execution worker stopped"})),
                    Instant::now(),
                ),
            Err(_) => self.connections[index].close = true,
        }
    }
}
