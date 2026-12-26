use super::*;
pub(in crate::coordinator) fn read_frame_until<T: DeserializeOwned>(
    stream: &mut TcpStream,
    deadline: Instant,
) -> Result<T, String> {
    read_frame_with_policy(stream, Some(deadline))
}

pub(super) fn read_frame_with_policy<T: DeserializeOwned>(
    stream: &mut TcpStream,
    deadline: Option<Instant>,
) -> Result<T, String> {
    configure(stream)?;
    let mut payload = frame::buffer()?;
    let mut buffer = [0_u8; 8192];
    let mut deadline = deadline;
    loop {
        crate::api::cancel::check()?;
        stream::check_read_timeout(deadline)?;
        let Some(read) = chunk::receive(stream, &mut buffer, deadline, payload.is_empty())? else {
            continue;
        };
        deadline.get_or_insert_with(|| Instant::now() + COORDINATOR_FRAME_TIMEOUT);
        if frame::append(&mut payload, &buffer[..read])? {
            return serde_json::from_slice(&payload).map_err(|error| {
                format!("failed to decode repository coordinator frame: {error}")
            });
        }
    }
}
