use super::*;
use std::{
    ffi::CString,
    io,
    os::{
        fd::{AsRawFd, BorrowedFd, FromRawFd},
        unix::{
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
            process::CommandExt,
        },
    },
    sync::Once,
};
const WATCH_ENV: &str = "CODEBASE_GRAPH_GUARDIAN_WATCH_FD_V2";
const GROUP_ENV: &str = "CODEBASE_GRAPH_GROUP_V2";
const FD_ENV: &str = "CODEBASE_GRAPH_CONTAINMENT_FD_V2";
const PROOF_ENV: &str = "CODEBASE_GRAPH_CONTAINMENT_PROOF_V2";
static WATCHDOG: Once = Once::new();
pub(super) struct Contained {
    child: Child,
    gate: Option<ChildStdin>,
    fifo: File,
    writer: Option<File>,
    proof: BuildDescriptorV2,
    _lifetime_writer: File,
    teardown_attempted: bool,
}
mod configure;
mod exec;
mod exit;
mod fifo;
mod group;
mod handle;
mod inherited;
mod launch;
mod lifetime;
mod private;
mod probe;
mod signal;
mod spawn;
mod teardown;
mod watch;
mod writer;
pub(super) use configure::configure_inherited_command;
pub(super) use exec::run_exec;
pub(super) use group::validate_inherited;
use inherited::inherited_proof;
pub(super) use private::{create_private_dir, create_private_file};
use probe::fifo_empty;
pub(super) fn recover_empty(d: &BuildDescriptorV2) -> Result<bool, String> {
    crate::storage::containment::probe_descriptor(d)
}
mod ack;
mod private_fifo;
#[cfg(test)]
mod tests;

mod guardian;
pub(super) use guardian::{configure_guardian, exit_signal, secure_workdir};
