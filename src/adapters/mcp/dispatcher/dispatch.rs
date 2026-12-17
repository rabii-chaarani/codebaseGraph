use super::*;
impl Dispatcher {
    pub(super) fn dispatch(
        &mut self,
        id: u64,
        options: &McpHttpOptions,
        control: &mut Control,
        worker: &ExecutionWorker,
    ) {
        let Some(index) = self.connections.iter().position(|c| c.id == id) else {
            return;
        };
        let request = self.connections[index]
            .request
            .take()
            .expect("ready request remains owned by its connection");
        let snapshot = self.snapshot(options);
        if let Some(result) = control(&request, snapshot) {
            self.respond(index, result.response);
            if result.shutdown_after_response {
                self.shutdown(id);
            }
            return;
        }
        self.handle(index, request, options, worker);
    }
    fn handle(
        &mut self,
        index: usize,
        request: HttpRequest,
        options: &McpHttpOptions,
        worker: &ExecutionWorker,
    ) {
        match prepare_deferred_tool_call(
            options,
            &self.sessions,
            &request,
            self.connections[index].accepted_at,
        ) {
            Err(response) => self.respond(index, response),
            Ok(None) => {
                let response = super::super::http::handle_mcp_http_request(
                    options,
                    &mut self.sessions,
                    request,
                );
                self.respond(index, response);
            }
            Ok(Some((message, context))) => self.submit(index, request, message, context, worker),
        }
    }
    pub(super) fn respond(&mut self, index: usize, response: HttpResponse) {
        self.connections[index].set_response(response, Instant::now());
        self.count();
    }
    pub(super) fn count(&mut self) {
        self.handled_requests = self.handled_requests.saturating_add(1);
    }
}
