use super::*;
pub(in crate::coordinator) fn write_frame_until<T: Serialize>(
    stream: &mut TcpStream,
    value: &T,
    deadline: Instant,
) -> Result<(), String> {
    let payload = frame::encode(value)?;
    configure(stream)?;
    write::write_all(stream, &payload, deadline)
}
pub(super) fn configure(stream: &TcpStream) -> Result<(), String> {
    stream
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure coordinator stream: {error}"))
}
pub(super) fn pause(deadline: Option<Instant>) {
    let pause = deadline
        .map(|deadline| {
            COORDINATOR_POLL_INTERVAL.min(deadline.saturating_duration_since(Instant::now()))
        })
        .unwrap_or(COORDINATOR_POLL_INTERVAL);
    if !pause.is_zero() {
        thread::sleep(pause);
    }
}
pub(super) fn check_read_timeout(deadline: Option<Instant>) -> Result<(), String> {
    if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
        return Err("timed out reading repository coordinator frame".to_string());
    }
    Ok(())
}
