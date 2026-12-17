use super::*;

pub(super) fn fixed(
    stream: &mut TcpStream,
    response: &mut Vec<u8>,
    deadline: Instant,
    expected_len: usize,
) -> Result<(), String> {
    let mut buffer = [0u8; 8192];
    response.truncate(expected_len);
    while response.len() < expected_len {
        let read_limit = (expected_len - response.len()).min(buffer.len());
        let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
        if count == 0 {
            return Err("managed MCP daemon returned an incomplete HTTP response".to_string());
        }
        response.extend_from_slice(&buffer[..count]);
    }
    Ok(())
}
pub(super) fn until_close(
    stream: &mut TcpStream,
    response: &mut Vec<u8>,
    deadline: Instant,
) -> Result<(), String> {
    let mut buffer = [0u8; 8192];
    while response.len() <= MAX_RESPONSE_BYTES {
        let read_limit = (MAX_RESPONSE_BYTES + 1 - response.len()).min(buffer.len());
        let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
        if count == 0 {
            break;
        }
        response.extend_from_slice(&buffer[..count]);
    }
    if response.len() > MAX_RESPONSE_BYTES {
        return Err("managed MCP daemon response exceeded the bounded size".to_string());
    }
    Ok(())
}
