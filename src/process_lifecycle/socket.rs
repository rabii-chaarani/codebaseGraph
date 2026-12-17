use super::*;
pub(super) fn read_socket_frame(
    stream: &mut TcpStream,
    deadline: Instant,
) -> Result<Vec<u8>, String> {
    let mut frame = Vec::new();
    let mut byte = [0u8];
    while frame.len() < MAX_FRAME {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("guardian frame deadline expired")?;
        if remaining.is_zero() {
            return Err("guardian frame deadline expired".into());
        }
        stream.set_read_timeout(Some(remaining)).map_err(err)?;
        match stream.read(&mut byte) {
            Ok(0) => return Err("guardian control stream closed before frame".into()),
            Ok(_) => {
                if byte[0] == b'\n' {
                    return Ok(frame);
                }
                frame.push(byte[0]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(err(e)),
        }
    }
    Err("guardian frame exceeds limit".into())
}
