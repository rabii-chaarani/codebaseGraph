use super::*;
pub(super) fn write_all(
    stream: &mut TcpStream,
    payload: &[u8],
    deadline: Instant,
) -> Result<(), String> {
    let mut offset = 0;
    while offset < payload.len() {
        crate::api::cancel::check()?;
        if Instant::now() >= deadline {
            return Err("timed out writing repository coordinator frame".to_string());
        }
        match stream.write(&payload[offset..]) {
            Ok(0) => return Err("repository coordinator stream closed while writing".to_string()),
            Ok(written) => offset += written,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                pause(Some(deadline));
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                return Err(format!(
                    "failed to write repository coordinator frame: {error}"
                ));
            }
        }
    }
    Ok(())
}
