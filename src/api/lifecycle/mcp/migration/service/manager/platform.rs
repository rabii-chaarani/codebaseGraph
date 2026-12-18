use super::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(in crate::api::lifecycle::mcp::migration::service) use linux::{path, unregister};
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(in crate::api::lifecycle::mcp::migration::service) use macos::{path, unregister};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(in crate::api::lifecycle::mcp::migration::service) use windows::{path, unregister};
