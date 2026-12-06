mod configured;
mod model;
mod reserve;
mod resolve;
mod selection;

pub(super) use self::model::Selectors;
pub(super) use self::selection::read;

#[cfg(unix)]
pub(super) const PATH_BYTES: usize = libc::PATH_MAX as usize;
#[cfg(windows)]
const PATH_BYTES: usize = 131072;
#[cfg(not(any(unix, windows)))]
pub(super) const PATH_BYTES: usize = 4096;
