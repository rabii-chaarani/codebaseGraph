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
impl std::ops::Deref for GuardianChild {
    type Target = Child;
    fn deref(&self) -> &Child {
        self.0.as_ref().expect("guardian exists")
    }
}
impl std::ops::DerefMut for GuardianChild {
    fn deref_mut(&mut self) -> &mut Child {
        self.0.as_mut().expect("guardian exists")
    }
}
impl Drop for GuardianChild {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            if !matches!(child.try_wait(), Ok(Some(_))) {
                thread::spawn(move || {
                    let _ = child.wait();
                });
            }
        }
    }
}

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
impl PreparedChild {
    pub fn prepare(mut spec: SpawnSpec) -> Result<Self, String> {
        // Recovery evidence must survive later process cwd changes. Program and
        // argument interpretation still uses the caller's inherited cwd/PATH.
        if spec.workspace.is_relative() || spec.stderr_path.is_relative() {
            let cwd = std::env::current_dir().map_err(err)?;
            if spec.workspace.is_relative() {
                spec.workspace = cwd.join(&spec.workspace);
            }
            if spec.stderr_path.is_relative() {
                spec.stderr_path = cwd.join(&spec.stderr_path);
            }
        }
        let workspace_startup =
            crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding::discover(
                &spec.workspace,
            )
            .map_err(err)?;
        let _parent_startup = workspace_startup
            .as_ref()
            .map(|binding| binding.acquire())
            .transpose()
            .map_err(err)?;
        fs::create_dir_all(&spec.workspace).map_err(err)?;
        let build_id = random_id()?;
        let dir = spec.workspace.join(format!(".lifecycle-{build_id}"));
        let fresh_lifecycle = FreshLifecycleDirectory::create(&dir)?;
        if let Ok(Some(created)) =
            crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory::from_lifecycle(
                &fresh_lifecycle,
            )
        {
            let _ =
                crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(&created);
        }
        drop(fresh_lifecycle);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(err)?;
        }
        let lease_path = dir.join("lease");
        create_bound_private_control(&lease_path)?;
        let descriptor = BuildDescriptorV2 {
            version: 2,
            build_id,
            lifecycle_dir: dir.clone(),
            endpoint: String::new(),
            nonce: random_id()?,
            worker_pid: 0,
            guardian_pid: 0,
            proof: ContainmentProof::Pending,
        };
        write_json(
            &dir.join("launch.json"),
            &Launch {
                spec: spec.clone(),
                descriptor,
                workspace_startup,
            },
        )?;
        let guardian_executable = match &spec.guardian_executable {
            Some(executable) => executable.clone(),
            None => std::env::current_exe().map_err(err)?,
        };
        let mut command = Command::new(guardian_executable);
        command
            .args(["__codebase_graph_internal", "build-guardian-v2"])
            .arg(dir.join("launch.json"))
            .stdin(Stdio::piped())
            .stdout(match spec.stdout {
                OutputMode::Pipe => Stdio::piped(),
                OutputMode::Null => Stdio::null(),
            })
            .stderr(Stdio::from(open_private_append(&spec.stderr_path)?));
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        let mut guardian = GuardianChild(Some(command.spawn().map_err(err)?));
        let owner = guardian.stdin.take();
        let deadline = Instant::now() + Duration::from_secs(15);
        let descriptor = loop {
            if let Ok(bytes) = fs::read(dir.join("ready.json")) {
                break serde_json::from_slice(&bytes).map_err(err)?;
            }
            if let Some(status) = guardian.try_wait().map_err(err)? {
                return Err(format!(
                    "build guardian failed before READY: {status}; inspect {}",
                    spec.stderr_path.display()
                ));
            }
            if Instant::now() >= deadline {
                drop(owner);
                return Err(format!(
                    "build guardian READY timed out; retain {}",
                    dir.display()
                ));
            }
            thread::sleep(TICK);
        };
        Ok(Self {
            guardian,
            owner,
            descriptor,
            outcome: None,
        })
    }
    pub fn descriptor(&self) -> &BuildDescriptorV2 {
        &self.descriptor
    }
    pub fn id(&self) -> u32 {
        self.descriptor.worker_pid
    }
    pub fn start(&mut self) -> Result<(), String> {
        control(&self.descriptor, "START")
    }
    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.guardian.stdout.take()
    }
    pub fn try_wait(&mut self) -> Result<Option<ExitOutcome>, String> {
        if let Some(outcome) = &self.outcome {
            return Ok(self
                .guardian
                .try_wait()
                .map_err(err)?
                .map(|_| outcome.clone()));
        }
        match fs::read(self.descriptor.lifecycle_dir.join("receipt.json")) {
            Ok(bytes) => {
                let outcome: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
                self.outcome = Some(outcome.clone());
                Ok(self.guardian.try_wait().map_err(err)?.map(|_| outcome))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(status) = self.guardian.try_wait().map_err(err)? {
                    return Err(format!(
                        "guardian exited {status} without cleanup receipt; containment_unknown"
                    ));
                }
                Ok(None)
            }
            Err(e) => Err(err(e)),
        }
    }
    pub fn wait(&mut self) -> Result<ExitOutcome, String> {
        loop {
            if let Some(o) = self.try_wait()? {
                return Ok(o);
            }
            thread::sleep(TICK)
        }
    }
    pub fn terminate(&mut self, reason: &str) -> Result<ExitOutcome, String> {
        control(&self.descriptor, &format!("CANCEL {reason}"))?;
        let deadline = Instant::now() + DEADLINE + Duration::from_secs(1);
        loop {
            if let Some(o) = self.try_wait()? {
                return Ok(o);
            }
            if Instant::now() >= deadline {
                return Err("containment_unknown: guardian teardown deadline expired".into());
            }
            thread::sleep(TICK)
        }
    }
}
impl Drop for PreparedChild {
    fn drop(&mut self) {
        self.owner.take();
    }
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
pub(crate) fn recover_descriptor(d: &BuildDescriptorV2) -> Result<RecoveryOutcome, String> {
    if d.version != 2 {
        return Ok(RecoveryOutcome::ContainmentUnknown(
            "unsupported containment descriptor version; restart daemon".into(),
        ));
    }
    if let Ok(bytes) = fs::read(d.lifecycle_dir.join("receipt.json")) {
        let o: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
        if o.containment_empty {
            return Ok(RecoveryOutcome::Terminated(o));
        }
    }
    if platform::recover_empty(d)? {
        return Ok(RecoveryOutcome::Empty);
    }
    if control(d, "CANCEL recovery").is_err() {
        return Ok(RecoveryOutcome::ContainmentUnknown(
            "guardian unavailable and containment is not proven empty".into(),
        ));
    }
    let deadline = Instant::now() + DEADLINE + Duration::from_secs(1);
    loop {
        if let Ok(bytes) = fs::read(d.lifecycle_dir.join("receipt.json")) {
            let o: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
            return Ok(if o.containment_empty {
                RecoveryOutcome::Terminated(o)
            } else {
                RecoveryOutcome::ContainmentUnknown(o.to_string())
            });
        }
        if Instant::now() >= deadline {
            return Ok(RecoveryOutcome::ContainmentUnknown(
                "recovery teardown deadline expired".into(),
            ));
        }
        thread::sleep(TICK)
    }
}
/// Checks all lifecycle leases, including workspaces lacking global worker state.
/// The caller owns removal of the workspace and result files.
pub(crate) fn cleanup_if_inactive(workspace: &Path) -> Result<bool, String> {
    crate::storage::containment::probe_registry(workspace)
}
pub(crate) fn run_internal(args: &[String]) -> Result<Option<()>, String> {
    match args.first().map(String::as_str) {
        Some("build-guardian-v2") => {
            if args.len() != 2 {
                return Err("guardian v2 requires exactly one launch path".into());
            }
            run_guardian(Path::new(&args[1]))?;
            Ok(Some(()))
        }
        Some("contained-exec-v2") => {
            if args.len() != 2 {
                return Err("contained exec v2 requires exactly one launch path".into());
            }
            platform::run_exec(Path::new(&args[1]))?;
            Ok(Some(()))
        }
        _ => Ok(None),
    }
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
