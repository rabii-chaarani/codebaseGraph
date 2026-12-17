use super::*;
use fs2::FileExt;
use std::{
    fs::File,
    path::Path,
    thread,
    time::{Duration, Instant},
};
pub(in crate::adapters::mcp::daemon) fn acquire_bounded_lock(
    path: &Path,
    timeout: Duration,
) -> Result<File, String> {
    let file = open_private_file(path)?;
    let deadline = Instant::now() + timeout;
    loop {
        match file.try_lock_exclusive() {
            Ok(()) => return Ok(file),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(25));
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                return Err(format!(
                    "timed out waiting for daemon service lock {}",
                    path.display()
                ));
            }
            Err(error) => {
                return Err(format!(
                    "failed to acquire daemon service lock {}: {error}",
                    path.display()
                ));
            }
        }
    }
}
