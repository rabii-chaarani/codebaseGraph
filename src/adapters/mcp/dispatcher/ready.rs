use super::*;
impl Dispatcher {
    pub(super) fn read_ready(&mut self, now: Instant) -> (bool, Vec<u64>) {
        let mut made_progress = false;
        let mut request_ids = Vec::new();
        for connection in &mut self.connections {
            if connection.close {
                continue;
            }
            if connection.response_bytes.is_none() && connection.waiting_job.is_none() {
                let previous_len = connection.request_bytes.len();
                match read_request_tick(connection, now) {
                    ReadProgress::Pending => {}
                    ReadProgress::Ready(request) => {
                        connection.request = Some(request);
                        request_ids.push(connection.id);
                    }
                    ReadProgress::Respond(response) => {
                        if response.status == 408 {
                            self.deadline_expirations = self.deadline_expirations.saturating_add(1);
                        }
                        connection.set_response(response, now);
                    }
                    ReadProgress::Closed => connection.close = true,
                }
                made_progress |= connection.request_bytes.len() != previous_len;
            }
        }
        (made_progress, request_ids)
    }
}
