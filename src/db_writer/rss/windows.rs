use std::io;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};

pub(crate) fn sample_process_rss(pid: u32) -> io::Result<u64> {
    // SAFETY: the handle is checked before use and closed on every path below.
    let handle =
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }

    read_and_close(handle)
}
fn read_and_close(handle: windows_sys::Win32::Foundation::HANDLE) -> io::Result<u64> {
    let counters_size = u32::try_from(std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>())
        .expect("PROCESS_MEMORY_COUNTERS_EX size should fit u32");
    let mut counters = PROCESS_MEMORY_COUNTERS_EX {
        cb: counters_size,
        ..Default::default()
    };
    // SAFETY: `counters` is correctly sized and writable for the duration of the call.
    let status = unsafe {
        GetProcessMemoryInfo(
            handle,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            counters_size,
        )
    };
    // SAFETY: `handle` was returned by `OpenProcess` and has not been closed yet.
    unsafe { CloseHandle(handle) };
    if status == 0 {
        return Err(io::Error::last_os_error());
    }
    u64::try_from(counters.PrivateUsage)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "private usage exceeds u64"))
}
