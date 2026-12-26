use super::*;
pub(super) fn read_control_frame(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    read_control_frame_with_timeout(stream, Duration::from_millis(100))
}
pub(super) fn read_control_frame_with_timeout(
    stream: &mut TcpStream,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    stream.set_nonblocking(false).map_err(err)?;
    read_socket_frame(stream, Instant::now() + timeout)
}
#[cfg(test)]
pub(super) fn read_frame(reader: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut frame = Vec::new();
    let mut b = [0];
    while frame.len() < MAX_FRAME {
        reader.read_exact(&mut b).map_err(err)?;
        if b[0] == b'\n' {
            return Ok(frame);
        }
        frame.push(b[0]);
    }
    Err("guardian frame exceeds limit".into())
}
