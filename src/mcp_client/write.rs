use super::*;
pub(super) fn write_all_until(
    stream: &mut TcpStream,
    mut bytes: &[u8],
    deadline: Instant,
    operation: &str,
) -> Result<(), String> {
    while !bytes.is_empty() {
        let remaining = remaining_until(deadline, "managed MCP request")?;
        stream
            .set_write_timeout(Some(remaining))
            .map_err(|error| format_io_error(operation, error))?;
        match stream.write(bytes) {
            Ok(0) => return Err(format!("{operation}: connection closed while writing")),
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(format_io_error(operation, error)),
        }
    }
    Ok(())
}
