use super::*;
pub(super) fn fifo_empty(fifo: &mut File) -> Result<bool, String> {
    let mut byte = [0];
    match fifo.read(&mut byte) {
        Ok(0) => Ok(true),
        Ok(_) => Err("containment FIFO unexpectedly contains bytes".into()),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(err(e)),
    }
}
