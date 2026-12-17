use super::*;
pub(super) fn read_until(
    stream: &mut TcpStream,
    buffer: &mut [u8],
    deadline: Instant,
) -> Result<usize, String> {
    loop {
        let remaining = remaining_until(deadline, "managed MCP response")?;
        stream.set_read_timeout(Some(remaining)).map_err(|error| {
            format_io_error("failed to read managed MCP daemon response", error)
        })?;
        match stream.read(buffer) {
            Ok(count) => return Ok(count),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(format_io_error(
                    "failed to read managed MCP daemon response",
                    error,
                ));
            }
        }
    }
}
