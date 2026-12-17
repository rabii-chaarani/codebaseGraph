use super::*;
impl Contained {
    pub fn exited(&mut self) -> Result<bool, String> {
        let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
        let rc = unsafe {
            libc::waitid(
                libc::P_PID,
                self.child.id() as libc::id_t,
                info.as_mut_ptr(),
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if rc != 0 {
            return Err(format!(
                "waitid for owned worker {}: {}",
                self.child.id(),
                io::Error::last_os_error()
            ));
        }
        let info = unsafe { info.assume_init() };
        Ok(terminal(info))
    }
}
fn terminal(info: libc::siginfo_t) -> bool {
    #[cfg(target_os = "linux")]
    let pid = unsafe { info.si_pid() };
    #[cfg(not(target_os = "linux"))]
    let pid = info.si_pid;
    // Darwin can return CLD_STOPPED despite WEXITED. A nonzero pid is
    // therefore an observation, not exit proof; keep stopped/traced or
    // continued children alive until an actual exit class is reported.
    is_exit(pid, info.si_code)
}
pub(super) fn is_exit(pid: libc::pid_t, code: i32) -> bool {
    pid != 0 && matches!(code, libc::CLD_EXITED | libc::CLD_KILLED | libc::CLD_DUMPED)
}
