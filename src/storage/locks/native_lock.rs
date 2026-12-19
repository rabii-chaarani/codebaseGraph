//! Native transitions on the writer lease held during Direct admission.
use super::LockMode;
use std::{fs::File, io};

#[cfg_attr(windows, path = "native_lock/windows.rs")]
#[cfg_attr(unix, path = "native_lock/unix.rs")]
mod platform;
pub(super) use platform::finish_direct_read;
