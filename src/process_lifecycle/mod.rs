//! Private, capability-authenticated build containment. PIDs are diagnostic only.
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{BufWriter, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;
const TICK: Duration = Duration::from_millis(25);
const DEADLINE: Duration = Duration::from_secs(5);
const MAX_FRAME: usize = 4096;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum OutputMode {
    Pipe,
    Null,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct SpawnSpec {
    pub program: PathBuf,
    #[serde(default)]
    pub guardian_executable: Option<PathBuf>,
    pub args: Vec<std::ffi::OsString>,
    pub workspace: PathBuf,
    pub stderr_path: PathBuf,
    pub stdout: OutputMode,
    pub parent_rss_pid: Option<u32>,
}
pub(crate) use crate::storage::containment::{BuildDescriptorV2, ContainmentProof, ExitOutcome};
#[derive(Debug)]
pub(crate) enum RecoveryOutcome {
    Empty,
    Terminated(ExitOutcome),
    ContainmentUnknown(String),
}
#[derive(Serialize, Deserialize)]
struct Launch {
    spec: SpawnSpec,
    descriptor: BuildDescriptorV2,
    #[serde(default)]
    workspace_startup:
        Option<crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding>,
}
#[derive(Serialize, Deserialize)]
struct Control {
    nonce: String,
    command: String,
}

// The owner lifetime pipe is dropped before this guard. Reaping happens on a
// dedicated thread so Drop remains bounded even when a guardian is stopped.
struct GuardianChild(Option<Child>);

/// Minted only by actual owner-private directory creation, retaining its
/// physical directory through the optional origin binding operation.
pub(crate) struct FreshLifecycleDirectory {
    path: PathBuf,
    directory: crate::storage::locks::RootedDirectory,
}

/// O_EXCL owner-private file birth; only this module's actual platform
/// creation branch can construct it. No File/bool conversion is exposed.
pub(crate) struct FreshLifecycleFile {
    path: PathBuf,
    file: File,
}

pub(crate) struct PreparedChild {
    guardian: GuardianChild,
    owner: Option<ChildStdin>,
    descriptor: BuildDescriptorV2,
    outcome: Option<ExitOutcome>,
}

mod child;
mod launch;
mod prepare;
mod ready;
mod resolve;
mod workdir;

mod cancel;
mod internal;
mod prepared;
mod receipt;
mod recover;
mod wait;
pub(crate) use internal::run_internal;
pub(crate) fn recover_descriptor(d: &BuildDescriptorV2) -> Result<RecoveryOutcome, String> {
    recover::resolve(d)
}
pub(crate) fn configure_inherited_command(command: &mut Command) -> Result<(), String> {
    platform::configure_inherited_command(command)
}
pub(crate) fn inherited_containment() -> Result<bool, String> {
    platform::validate_inherited()
}
pub(crate) fn validate_inherited_containment() -> Result<(), String> {
    if platform::validate_inherited()? {
        Ok(())
    } else {
        Err("protected helper requires v2 build containment; restart the daemon".into())
    }
}
/// Checks all lifecycle leases, including workspaces lacking global worker state.
/// The caller owns removal of the workspace and result files.
pub(crate) fn cleanup_if_inactive(workspace: &Path) -> Result<bool, String> {
    crate::storage::containment::probe_registry(workspace)
}

struct Supervision {
    started: bool,
    high_water: u64,
    supervision_error: Option<String>,
    cancelled: bool,
}
mod announce;
mod dispatch;
mod guardian;
mod lease;
mod listener;
mod owner;
mod poll;
mod report;
mod sample;
mod supervise;
use guardian::run_guardian;
mod barrier;
mod control;
mod endpoint;
mod frame;
mod socket;
use barrier::before_ready_barrier;
use control::control;
use frame::read_control_frame;
#[cfg(test)]
use frame::{read_control_frame_with_timeout, read_frame};
use socket::read_socket_frame;
mod nonce;
use nonce::random_id;
fn err(e: impl fmt::Display) -> String {
    e.to_string()
}

mod append;
mod fresh;
mod publish;
mod temporary;
mod tracked;
use append::{create_bound_private_control, open_private_append};
use publish::write_json;
pub(crate) use publish::{write_private_json, write_private_json_new, write_private_json_recorded};
#[cfg(test)]
mod tests;

#[cfg(any(windows, test))]
mod windows_argument;

#[cfg(any(windows, test))]
mod windows_membership;

#[cfg(test)]
#[test]
fn windows_identity_rejects_short_job_name() {
    assert!(windows_identity::check("Global\\codebase-graph-v2-a").is_err());
}

#[cfg(any(windows, test))]
mod windows_identity;
