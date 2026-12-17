use super::*;
impl Dispatcher {
    pub(super) fn submit(
        &mut self,
        index: usize,
        request: HttpRequest,
        message: serde_json::Value,
        context: ExecutionContext,
        worker: &ExecutionWorker,
    ) {
        let state = request
            .header("mcp-session-id")
            .and_then(|session_id| self.sessions.snapshot_session(session_id))
            .expect("deferred request session was validated");
        if context.remaining().is_err() {
            self.respond(index, deadline_tool_response(&request));
            self.deadline_expirations = self.deadline_expirations.saturating_add(1);
        } else if self.active_job.is_some() {
            self.respond(index, graph_busy_response(&request));
        } else {
            let deadline = context.deadline;
            let job = ExecutionJob {
                connection_id: self.connections[index].id,
                request: request.clone(),
                state,
                message,
                context,
            };
            self.enqueue(index, worker, job, WaitingJob { deadline, request });
        }
    }
}
