use super::*;
pub(super) fn read_http_response(
    stream: &mut TcpStream,
    deadline: Instant,
) -> Result<Vec<u8>, String> {
    let mut response = Vec::new();

    let split = preamble::header(stream, &mut response, deadline)?;
    let head = String::from_utf8_lossy(&response[..split]);
    if let Some(length) = framing::body_length(&head) {
        let expected = framing::end(split + 4, length)?;
        body::fixed(stream, &mut response, deadline, expected)?;
    } else {
        body::until_close(stream, &mut response, deadline)?;
    }
    Ok(response)
}
