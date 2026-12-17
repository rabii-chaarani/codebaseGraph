use super::*;
pub(super) fn wait(child: &mut Child, timeout: u64) -> Result<(), Value> {
    let deadline = Instant::now() + Duration::from_secs(timeout);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => return Err(verification_error("configured MCP command timed out")),
            Err(error) => {
                return Err(verification_error(&format!(
                    "configured MCP command status could not be read: {error}"
                )))
            }
        }
    }
    Ok(())
}
