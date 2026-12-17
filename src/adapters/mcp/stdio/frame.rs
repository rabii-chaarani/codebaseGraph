use std::io::BufRead;
pub(super) fn read_body(input: &mut impl BufRead, length: usize) -> Result<Vec<u8>, String> {
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = input
            .read_line(&mut line)
            .map_err(|error| format!("failed to read MCP headers: {error}"))?;
        if bytes == 0 || line == "\n" || line == "\r\n" {
            break;
        }
    }
    let mut body = vec![0_u8; length];
    input
        .read_exact(&mut body)
        .map_err(|error| format!("Body ended before Content-Length bytes were read: {error}"))?;
    Ok(body)
}
