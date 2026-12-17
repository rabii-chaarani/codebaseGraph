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
fn run_guardian(path: &Path) -> Result<(), String> {
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    // The child opens its OWN shared gate before acquiring lifecycle ownership.
    // Inherited descriptors are not portable evidence of parent liveness.
    let startup = launch
        .workspace_startup
        .as_ref()
        .map(|binding| binding.acquire())
        .transpose()
        .map_err(err)?;
    let mut d = launch.descriptor;
    let lease = OpenOptions::new()
        .read(true)
        .write(true)
        .open(d.lifecycle_dir.join("lease"))
        .map_err(err)?;
    lease.lock_exclusive().map_err(err)?;
    if let Some(startup) = &startup {
        startup.recheck_building().map_err(err)?;
    }
    if d.lifecycle_dir.join("retired").exists()
        || d.lifecycle_dir.join("receipt.json").exists()
        || !path.is_file()
    {
        return Err("build startup was retired before containment; no worker was spawned".into());
    }
    let owner_gone = Arc::new(AtomicBool::new(false));
    let monitor = owner_gone.clone();
    thread::spawn(move || {
        let mut byte = [0];
        loop {
            match std::io::stdin().read(&mut byte) {
                Ok(0) | Err(_) => {
                    monitor.store(true, Ordering::Release);
                    break;
                }
                Ok(_) => {}
            }
        }
    });
    let listener = TcpListener::bind("127.0.0.1:0").map_err(err)?;
    listener.set_nonblocking(true).map_err(err)?;
    d.endpoint = listener.local_addr().map_err(err)?.to_string();
    d.guardian_pid = std::process::id();
    let mut child = platform::Contained::spawn(&launch.spec, &mut d)?;
    d.worker_pid = child.id();
    let mut started = false;
    let mut high_water = 0;
    let mut supervision_error = before_ready_barrier(&d, &owner_gone).err();
    let mut cancelled = owner_gone.load(Ordering::Acquire);
    if !cancelled && supervision_error.is_none() {
        if let Err(e) = write_json(&d.lifecycle_dir.join("ready.json"), &d) {
            supervision_error = Some(e);
        }
    }
    drop(startup);
    loop {
        if supervision_error.is_some() || cancelled {
            break;
        }
        if owner_gone.load(Ordering::Acquire) {
            cancelled = true;
            break;
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                match read_control_frame(&mut stream)
                    .and_then(|b| serde_json::from_slice::<Control>(&b).map_err(err))
                {
                    Ok(c) if c.nonce == d.nonce => {
                        if c.command == "START" {
                            if !started {
                                match child.start() {
                                    Ok(()) => started = true,
                                    Err(e) => supervision_error = Some(e),
                                }
                            }
                            let _ = stream.write_all(b"OK\n");
                        } else if c.command.starts_with("CANCEL ") {
                            cancelled = true;
                            let _ = stream.write_all(b"OK\n");
                        } else if c.command == "PING" {
                            let _ = stream.write_all(b"OK\n");
                        } else {
                            let _ = stream.write_all(b"ERR\n");
                        }
                    }
                    _ => {
                        let _ = stream.write_all(b"ERR\n");
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => supervision_error = Some(err(e)),
        }
        if cancelled || supervision_error.is_some() {
            break;
        }
        match child.exited() {
            Ok(true) => break,
            Ok(false) => {}
            Err(e) => {
                supervision_error = Some(e);
                break;
            }
        }
        if started {
            if let Ok(rss) = crate::db_writer::sample_process_rss(child.id()) {
                let parent_rss = launch
                    .spec
                    .parent_rss_pid
                    .and_then(|pid| crate::db_writer::sample_process_rss(pid).ok())
                    .unwrap_or(0);
                let observed = rss.saturating_add(parent_rss);
                high_water = high_water.max(observed);
            }
        }
        thread::sleep(TICK);
    }
    let result = child.teardown(Instant::now() + DEADLINE);
    let mut outcome = ExitOutcome {
        success: false,
        code: None,
        signal: None,
        high_water_bytes: high_water,
        cancelled,
        containment_empty: result.is_ok(),
        supervision_error,
    };
    match result {
        Ok(status) => {
            outcome.code = status.code();
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                outcome.signal = status.signal();
            }
            outcome.success = status.success() && !cancelled && outcome.supervision_error.is_none();
        }
        Err(e) => {
            outcome.supervision_error = Some(format!("containment_unknown: {e}"));
            eprintln!("containment_unknown: {e}");
        }
    }
    write_json(&d.lifecycle_dir.join("receipt.json"), &outcome)?;
    drop(lease);
    Ok(())
}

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
fn random_id() -> Result<String, String> {
    let mut b = [0; 32];
    getrandom::fill(&mut b).map_err(err)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}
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
#[cfg(test)]
#[test]
fn control_payload_rejects_oversized_commands() {
    assert!(control::payload("nonce", &"a".repeat(MAX_FRAME)).is_err());
}

#[cfg(test)]
#[test]
fn private_json_stream_writes_exact_encoding() {
    let dir = std::env::temp_dir().join(random_id().unwrap());
    fs::create_dir(&dir).unwrap();
    let path = dir.join("value");
    write_private_json_new(&path, &42).unwrap();
    assert_eq!(fs::read(path).unwrap(), b"42");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn resolve_workspace_keeps_program_relative() {
    let mut spec = SpawnSpec {
        program: "app".into(),
        guardian_executable: None,
        args: vec![],
        workspace: "workspace".into(),
        stderr_path: "err".into(),
        stdout: OutputMode::Null,
        parent_rss_pid: None,
    };
    resolve::paths(&mut spec).unwrap();
    assert!(spec.workspace.is_absolute());
    assert!(spec.stderr_path.is_absolute());
    assert_eq!(spec.program, Path::new("app"));
}

#[cfg(test)]
#[test]
fn internal_dispatch_requires_launch_path() {
    assert!(run_internal(&["build-guardian-v2".into()]).is_err());
}
