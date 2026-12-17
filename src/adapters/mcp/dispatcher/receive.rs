use super::*;
pub(super) fn read_chunk(connection: &mut Connection) -> bool {
    if connection.request_bytes.len() < MAX_HTTP_HEADER_BYTES.saturating_add(MAX_HTTP_BODY_BYTES) {
        let remaining = MAX_READ_PER_TICK.min(
            MAX_HTTP_HEADER_BYTES
                .saturating_add(MAX_HTTP_BODY_BYTES)
                .saturating_sub(connection.request_bytes.len()),
        );
        let mut chunk = [0_u8; MAX_READ_PER_TICK];
        match connection.stream.read(&mut chunk[..remaining.max(1)]) {
            Ok(0) => return false,
            Ok(read) => connection.request_bytes.extend_from_slice(&chunk[..read]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    true
}
