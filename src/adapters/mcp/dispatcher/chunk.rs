use super::*;
pub(super) fn write_chunk(connection: &mut Connection) -> bool {
    let mut made_progress = false;
    let Some(bytes) = connection.response_bytes.as_ref() else {
        return false;
    };
    let end = (connection.response_offset + MAX_WRITE_PER_TICK).min(bytes.len());
    match connection
        .stream
        .write(&bytes[connection.response_offset..end])
    {
        Ok(0) => connection.close = true,
        Ok(written) => {
            made_progress = true;
            connection.response_offset += written;
            if connection.response_offset == bytes.len() {
                connection.close = true;
            }
        }
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
        Err(_) => connection.close = true,
    }
    made_progress
}
