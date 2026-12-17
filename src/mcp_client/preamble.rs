use super::*;
pub(super) fn header(
    stream: &mut TcpStream,
    response: &mut Vec<u8>,
    deadline: Instant,
) -> Result<usize, String> {
    let mut buffer = [0_u8; 8192];
    loop {
        let read_limit = (MAX_RESPONSE_BYTES + 1 - response.len()).min(buffer.len());
        if read_limit == 0 {
            return Err("managed MCP daemon response exceeded the bounded size".to_string());
        }
        let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
        if count == 0 {
            return Err("managed MCP daemon returned an invalid HTTP response".to_string());
        }
        response.extend_from_slice(&buffer[..count]);
        if let Some(split) = response.windows(4).position(|window| window == b"\r\n\r\n") {
            return Ok(split);
        }
    }
}
