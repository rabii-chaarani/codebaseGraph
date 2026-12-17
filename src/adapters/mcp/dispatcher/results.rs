use super::*;
pub(super) fn drain_worker_results(
    receiver: &Receiver<WorkerResult>,
    connections: &mut [Connection],
    active_job: &mut Option<u64>,
    now: Instant,
) -> u64 {
    let mut expired = 0_u64;
    while let Ok(result) = receiver.try_recv() {
        if *active_job == Some(result.connection_id) {
            *active_job = None;
        }
        if let Some(connection) = connections
            .iter_mut()
            .find(|connection| connection.id == result.connection_id)
        {
            if connection.response_bytes.is_some() {
                continue;
            }
            if expire(connection, now) {
                expired = expired.saturating_add(1);
            } else {
                connection.waiting_job = None;
                connection.set_response(result.response, now);
            }
        }
    }
    expired
}
pub(super) fn expire(connection: &mut Connection, now: Instant) -> bool {
    if connection.response_bytes.is_some() {
        return false;
    }
    let Some(waiting) = connection.waiting_job.as_ref() else {
        return false;
    };
    if waiting.deadline.is_none_or(|deadline| now < deadline) {
        return false;
    }
    let response = deadline_tool_response(&waiting.request);
    connection.waiting_job = None;
    connection.set_response(response, now);
    true
}
