use std::{io::Read, net::TcpStream, time::Instant};
pub(super) fn read_frame(stream: &mut TcpStream, deadline: Instant) -> Result<Vec<u8>, String> {
    let mut frame = Vec::new();
    let mut byte = [0u8];
    while frame.len() < 4096 {
        stream
            .set_read_timeout(Some(remaining(deadline)?))
            .map_err(|e| e.to_string())?;
        match stream.read(&mut byte) {
            Ok(0) => return Err("guardian control stream closed before frame".into()),
            Ok(_) => {
                if byte[0] == b'\n' {
                    return Ok(frame);
                }
                frame.push(byte[0])
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("guardian frame exceeds limit".into())
}
pub(super) fn remaining(deadline: Instant) -> Result<std::time::Duration, String> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| "guardian frame deadline expired".to_string())
}
