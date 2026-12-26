#[cfg_attr(unix, path = "range/unix.rs")]
#[cfg_attr(windows, path = "range/windows.rs")]
#[cfg_attr(not(any(unix, windows)), path = "range/unsupported.rs")]
mod platform;
mod read;
mod write;

pub(crate) use self::read::read_fixed_range;
pub(crate) use self::write::write_fixed_range;
pub(in crate::storage::locks) use platform::{is_locked_read, read_header};
