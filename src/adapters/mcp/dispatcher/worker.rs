use super::*;
impl ExecutionWorker {
    pub(super) fn start(options: McpHttpOptions) -> Result<Self, String> {
        let (sender, jobs) = mpsc::sync_channel(1);
        let (results, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("mcp-http-executor".to_string())
            .spawn(move || execution_worker_loop(options, jobs, results))
            .map_err(|error| format!("failed to start MCP HTTP execution worker: {error}"))?;
        Ok(Self {
            sender,
            receiver,
            thread: Some(thread),
        })
    }

    pub(super) fn stop_and_join(&mut self) {
        let _ = self.sender.send(WorkerMessage::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ExecutionWorker {
    fn drop(&mut self) {
        self.stop_and_join();
    }
}

fn execution_worker_loop(
    options: McpHttpOptions,
    jobs: Receiver<WorkerMessage>,
    results: Sender<WorkerResult>,
) {
    while let Ok(message) = jobs.recv() {
        match message {
            WorkerMessage::Stop => break,
            WorkerMessage::Execute(job) => {
                let response = catch_unwind(AssertUnwindSafe(|| {
                    let mut state = job.state;
                    handle_mcp_http_request_with_context(
                        &options,
                        &mut state,
                        job.request,
                        job.message,
                        job.context,
                    )
                }))
                .unwrap_or_else(|_| {
                    HttpResponse::json(500, json!({"error":"MCP execution worker failed"}))
                });
                let _ = results.send(WorkerResult {
                    connection_id: job.connection_id,
                    response,
                });
            }
        }
    }
}
