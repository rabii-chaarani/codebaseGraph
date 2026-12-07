#[cfg(any(test, windows))]
mod job_name;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(any(test, windows))]
pub(crate) use self::job_name::windows_job_name;
#[cfg(unix)]
pub(crate) use self::unix::probe_descriptor;
#[cfg(windows)]
pub(crate) use self::windows::probe_descriptor;
