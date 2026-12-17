use super::*;
pub(super) fn kill_group(pid: u32) -> Result<(), String> {
    if unsafe { libc::kill(-(pid as i32), libc::SIGKILL) } < 0 {
        let e = io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::ESRCH) {
            return Err(format!("killpg for owned worker {}: {e}", pid));
        }
    }
    Ok(())
}
impl Contained {
    pub(super) fn finished(&mut self) -> Result<bool, String> {
        Ok(fifo_empty(&mut self.fifo)? && self.exited()?)
    }
}
