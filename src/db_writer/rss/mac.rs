use std::io;
pub(crate) fn sample_process_rss(pid: u32) -> io::Result<u64> {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v2>::zeroed();
    // SAFETY: `info` points to writable storage for the exact RUSAGE_INFO_V2
    // structure requested, and `proc_pid_rusage` initializes it on success.
    let status = unsafe {
        libc::proc_pid_rusage(
            i32::try_from(pid)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "PID exceeds i32"))?,
            libc::RUSAGE_INFO_V2,
            info.as_mut_ptr().cast::<libc::rusage_info_t>(),
        )
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    // `ri_phys_footprint` is the current physical charge attributed to this
    // process. Unlike raw resident size, it excludes clean shared mappings, so
    // adding parent and child values does not count the same Ladybug/runtime
    // pages twice.
    // SAFETY: a successful `proc_pid_rusage` call initialized `info` above.
    Ok(unsafe { info.assume_init() }.ri_phys_footprint)
}
