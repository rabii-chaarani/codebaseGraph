use super::*;
pub(super) fn flush(
    connections: &mut [Connection],
    deadline_expirations: &mut u64,
    now: Instant,
) -> bool {
    let mut made_progress = false;
    for connection in connections {
        if results::expire(connection, now) {
            *deadline_expirations = deadline_expirations.saturating_add(1);
        }
        if connection.response_bytes.is_none() {
            continue;
        }
        if response_deadline_expired(connection, now) {
            connection.close = true;
            *deadline_expirations = deadline_expirations.saturating_add(1);
            continue;
        }
        made_progress |= write_chunk(connection);
    }
    made_progress
}
pub(super) fn response_deadline_expired(connection: &Connection, now: Instant) -> bool {
    connection
        .response_ready_at
        .is_some_and(|ready| now.saturating_duration_since(ready) >= RESPONSE_TIMEOUT)
}
