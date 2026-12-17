use super::*;
impl Dispatcher {
    pub(super) fn stopping(&self, max_requests: Option<usize>) -> bool {
        self.shutting_down || max_requests.is_some_and(|limit| self.handled_requests >= limit)
    }
    pub(super) fn done(&self, max_requests: Option<usize>) -> bool {
        self.stopping(max_requests) && self.active_job.is_none() && self.connections.is_empty()
    }
    pub(super) fn shutdown(&mut self, id: u64) {
        self.shutting_down = true;
        self.connections
            .retain(|c| c.id == id && c.response_bytes.is_some());
    }
}
