use super::*;
pub(super) fn start(watch_fd: i32, expected_group: i32) {
    WATCHDOG.call_once(move || {
        thread::spawn(move || {
            let mut byte = [0u8];
            loop {
                let result = unsafe { libc::read(watch_fd, byte.as_mut_ptr().cast(), 1) };
                if result < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                if result <= 0 {
                    if unsafe { libc::getpgrp() } == expected_group {
                        unsafe { libc::kill(-expected_group, libc::SIGKILL) };
                    }
                    break;
                }
            }
        });
    });
}
