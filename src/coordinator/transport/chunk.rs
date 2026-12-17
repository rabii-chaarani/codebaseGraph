use super::*;
pub(super) fn receive(
    stream: &mut TcpStream,
    buffer: &mut [u8],
    deadline: Option<Instant>,
    empty: bool,
) -> Result<Option<usize>, String> {
    match stream.read(buffer) {
        Ok(0) if empty => Err("repository coordinator frame is missing".to_string()),
        Ok(0) => Err("repository coordinator frame ended before newline".to_string()),
        Ok(read) => Ok(Some(read)),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
            pause(deadline);
            Ok(None)
        }
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => Ok(None),
        Err(error) => Err(format!(
            "failed to read repository coordinator frame: {error}"
        )),
    }
}
