//! Windows 10+ containment, atomically assigned at process creation.
use super::*;
use std::{
    ffi::{OsStr, OsString},
    mem::{size_of, size_of_val, zeroed},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
        process::ExitStatusExt,
    },
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{
        Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW, SECURITY_ATTRIBUTES,
    },
    Storage::FileSystem::{CreateDirectoryW, CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL},
    System::{JobObjects::*, Threading::*},
};

use windows_sys::Win32::System::SystemServices::JOB_OBJECT_QUERY;

const CONTEXT: &str = "CODEBASE_GRAPH_WINDOWS_JOB_V2";
struct Handle(HANDLE);
struct SecurityDescriptor(*mut core::ffi::c_void);
struct Attributes {
    storage: Vec<usize>,
    initialized: bool,
}
fn last(operation: &str) -> String {
    format!("{operation}: {}", std::io::Error::last_os_error())
}
fn job_name(d: &BuildDescriptorV2) -> Result<String, String> {
    crate::storage::containment::windows_job_name(d)
}

mod attributes;
mod encoding;
mod environment;
mod filesystem;
mod handle;
mod private;
mod security;
use encoding::{quote, wide};
use environment::environment;
use filesystem::filesystem_path;
use handle::duplicate;
pub(super) use private::{create_private_dir, create_private_file};
use security::owner_security;

mod active;
mod inherit;
mod limits;
mod recover;
mod start;
mod teardown;
use active::{active, await_empty};
pub(super) use inherit::validate_inherited;
pub(super) use recover::recover_empty;
pub(super) struct Contained {
    job: Handle,
    process: Handle,
    thread: Option<Handle>,
    pid: u32,
    teardown_attempted: bool,
}

mod create;
mod job;
mod list;
mod spawn;
mod startup;
pub(super) fn configure_inherited_command(_command: &mut Command) -> Result<(), String> {
    if validate_inherited()? {
        Ok(())
    } else {
        Err("protected phase requires Windows v2 containment".into())
    }
}
pub(super) fn run_exec(_path: &Path) -> Result<(), String> {
    Err(
        "contained-exec-v2 is Unix-only; Windows guardians create the target directly in its job"
            .into(),
    )
}

mod command;
#[cfg(test)]
mod tests;

mod guardian;
pub(super) use guardian::{configure_guardian, exit_signal, secure_workdir};
