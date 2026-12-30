fn random_hex() -> String {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).unwrap();
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

use super::*;
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};

fn wait_until(message: &str, mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if predicate() {
            return;
        }
        thread::sleep(Duration::from_millis(25));
    }
    panic!("{message}");
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    // A container's PID 1 may never reap orphans. Only reap a known fixture
    // descendant after it has actually exited and been adopted by this test.
    #[cfg(target_os = "linux")]
    if unsafe { libc::waitpid(pid as i32, std::ptr::null_mut(), libc::WNOHANG) } == pid as i32 {
        return false;
    }
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

#[cfg(windows)]
fn alive(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, WAIT_TIMEOUT},
        System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
    };
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let running = unsafe { WaitForSingleObject(handle, 0) == WAIT_TIMEOUT };
    unsafe {
        CloseHandle(handle);
    }
    running
}

// These PIDs are captured from the current fixture's ready/start handshake,
// never from legacy recovery metadata or a production server.
#[cfg(unix)]
fn pause(pid: u32) {
    assert_eq!(
        unsafe { libc::kill(pid as i32, libc::SIGSTOP) },
        0,
        "pause owned process {pid}"
    );
    // SIGSTOP delivery is asynchronous. Observe the stopped state before
    // fault injection so a still-running watchdog cannot win that race.
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut last_state = String::new();
    while Instant::now() < deadline {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        last_state = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() && last_state.starts_with('T') {
            return;
        }
        thread::sleep(Duration::from_millis(25));
    }
    panic!(
        "owned process {pid} did not reach the stopped-state barrier; last state: {last_state:?}"
    );
}

#[cfg(unix)]
fn resume(pid: u32) {
    unsafe {
        libc::kill(pid as i32, libc::SIGCONT);
    }
}

#[cfg(unix)]
fn terminate(pid: u32) {
    assert_eq!(
        unsafe { libc::kill(pid as i32, libc::SIGKILL) },
        0,
        "terminate owned process {pid}"
    );
}

#[cfg(windows)]
fn for_each_thread(pid: u32, action: impl Fn(windows_sys::Win32::Foundation::HANDLE)) {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD,
                THREADENTRY32,
            },
            Threading::{OpenThread, THREAD_SUSPEND_RESUME},
        },
    };
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    assert_ne!(snapshot, INVALID_HANDLE_VALUE);
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
    let mut found = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while found {
        if entry.th32OwnerProcessID == pid {
            let handle = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
            if !handle.is_null() {
                action(handle);
                unsafe {
                    CloseHandle(handle);
                }
            }
        }
        found = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    unsafe {
        CloseHandle(snapshot);
    }
}

#[cfg(windows)]
fn pause(pid: u32) {
    for_each_thread(pid, |handle| {
        assert_ne!(
            unsafe { windows_sys::Win32::System::Threading::SuspendThread(handle) },
            u32::MAX
        );
    });
}

#[cfg(windows)]
fn resume(pid: u32) {
    for_each_thread(pid, |handle| unsafe {
        windows_sys::Win32::System::Threading::ResumeThread(handle);
    });
}

#[cfg(windows)]
fn terminate(pid: u32) {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE},
    };
    let handle = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };
    assert!(!handle.is_null());
    assert_ne!(unsafe { TerminateProcess(handle, 125) }, 0);
    unsafe {
        CloseHandle(handle);
    }
}

fn control(descriptor: &Value, command: &str, nonce: &str) -> String {
    let mut payload = serde_json::to_vec(&json!({"nonce":nonce,"command":command})).unwrap();
    payload.push(b'\n');
    let address = descriptor["endpoint"].as_str().unwrap();
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream.write_all(&payload).unwrap();
    read_control_reply(stream)
}

fn read_control_reply(stream: TcpStream) -> String {
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply).unwrap();
    assert!(reply.ends_with('\n'), "incomplete control reply: {reply:?}");
    reply
}

#[test]
fn control_reply_does_not_wait_for_connection_eof() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (read, received) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.write_all(b"ERR\n").unwrap();
        // The connection stays open until the complete reply is consumed.
        received.recv_timeout(Duration::from_secs(3)).unwrap();
    });
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    assert_eq!(read_control_reply(stream), "ERR\n");
    read.send(()).unwrap();
    server.join().unwrap();
}

fn verify_bounded_control_channel(descriptor: &Value) {
    // The socket unit test covers delayed writes with an explicitly
    // nonblocking accepted stream. Here use the production client's complete
    // frame write so CI scheduling cannot consume half the frame deadline.
    let reply = control(descriptor, "PING", descriptor["nonce"].as_str().unwrap());
    assert_eq!(
        reply.trim(),
        "OK",
        "authenticated control frame was rejected"
    );

    let mut slow = TcpStream::connect(descriptor["endpoint"].as_str().unwrap()).unwrap();
    slow.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    slow.write_all(b"{\"nonce\":").unwrap();
    let mut trickle = slow.try_clone().unwrap();
    let writer = thread::spawn(move || {
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(40));
            if trickle.write_all(b" ").is_err() {
                break;
            }
        }
    });
    let started = Instant::now();
    let reply = read_control_reply(slow);
    assert_eq!(reply.trim(), "ERR");
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "trickled control input stalled supervision"
    );
    writer.join().unwrap();
}

fn read_json_when_present(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn find_json(root: &Path, name: &str) -> Option<(PathBuf, Value)> {
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = entry.file_type().ok()?;
        if kind.is_dir() {
            if let Some(found) = find_json(&path, name) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|file| file == name) {
            if let Some(value) = read_json_when_present(&path) {
                return Some((path, value));
            }
        }
    }
    None
}

fn hold_finished_leases(root: &Path, leases: &mut Vec<fs::File>) -> std::io::Result<bool> {
    use fs2::FileExt;

    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(".lifecycle-")
        {
            let lease = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(path.join("lease"))?;
            if lease.try_lock_exclusive().is_err() {
                return Ok(false);
            }
            // Recovery can retire a gated startup before any guardian writes
            // a terminal receipt. Inspect either proof while holding its lease.
            let empty_receipt = read_json_when_present(&path.join("receipt.json"))
                .is_some_and(|receipt| receipt["containment_empty"] == true);
            let retired =
                fs::read(path.join("retired")).is_ok_and(|marker| marker == b"retired-v2\n");
            // The owner can die after lease creation but before publishing any
            // launch/descriptor. Exclusive ownership plus an exact lease-only
            // namespace proves that pre-execution seam empty. Unknown files,
            // launch evidence and live leases remain protected.
            let lease_only = fs::read_dir(&path)?.try_fold(true, |only, entry| {
                let entry = entry?;
                let metadata = fs::symlink_metadata(entry.path())?;
                Ok::<_, std::io::Error>(
                    only && entry.file_name() == "lease"
                        && metadata.is_file()
                        && !metadata.file_type().is_symlink()
                        && metadata.len() == 0,
                )
            })?;
            if !empty_receipt && !retired && !lease_only {
                return Ok(false);
            }
            leases.push(lease);
        } else if !hold_finished_leases(&path, leases)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn remove_quiescent_repo(root: &Path) {
    fn directory_not_empty(error: &std::io::Error) -> bool {
        #[cfg(unix)]
        let code = libc::ENOTEMPTY;
        #[cfg(windows)]
        let code = windows_sys::Win32::Foundation::ERROR_DIR_NOT_EMPTY as i32;
        error.raw_os_error() == Some(code)
    }

    // Killing the owner is synchronous, but its independent guardian still
    // has to finish teardown and write the receipt. Keep its proof intact
    // until the lease is released, then hold that lease through deletion.
    wait_until(
        "fixture guardians did not finish before repository cleanup",
        || {
            let mut leases = Vec::new();
            match hold_finished_leases(root, &mut leases) {
                Ok(false) => return false,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return false,
                Err(error) => panic!("cannot check fixture containment: {error}"),
                Ok(true) => {}
            }
            match fs::remove_dir_all(root) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
                Err(error) if directory_not_empty(&error) => false,
                Err(error) => panic!("cannot remove quiescent fixture repository: {error}"),
            }
        },
    );
}

#[test]
fn fixture_cleanup_accepts_retired_startup_without_terminal_receipt() {
    let root = temp_repo();
    let lifecycle = root.join(".lifecycle-retired-startup");
    fs::create_dir(&lifecycle).unwrap();
    fs::write(lifecycle.join("lease"), b"").unwrap();
    fs::write(lifecycle.join("retired"), b"retired-v2\n").unwrap();
    let mut leases = Vec::new();
    assert!(
        hold_finished_leases(&root, &mut leases).unwrap(),
        "retired startup has proven empty containment without a guardian receipt"
    );
    drop(leases);
    remove_quiescent_repo(&root);
}

#[test]
fn fixture_cleanup_accepts_only_unlocked_empty_preexecution_lease() {
    use fs2::FileExt;
    let root = temp_repo();
    let lifecycle = root.join(".lifecycle-empty-startup");
    fs::create_dir(&lifecycle).unwrap();
    fs::write(lifecycle.join("lease"), b"").unwrap();
    assert_live_lease_blocks_cleanup(&root, &lifecycle);
    let foreign = lifecycle.join("foreign");
    fs::write(&foreign, b"must retain unknown startup evidence").unwrap();
    assert!(!hold_finished_leases(&root, &mut Vec::new()).unwrap());
    assert_eq!(
        fs::read(&foreign).unwrap(),
        b"must retain unknown startup evidence"
    );
    fs::remove_file(foreign).unwrap(); // This fixture created the negative sentinel.
    let mut leases = Vec::new();
    assert!(hold_finished_leases(&root, &mut leases).unwrap());
    assert_eq!(leases.len(), 1);
    assert!(
        fs::File::open(lifecycle.join("lease"))
            .unwrap()
            .try_lock_exclusive()
            .is_err(),
        "positive proof must retain its actual lease until fixture deletion"
    );
    drop(leases);
    remove_quiescent_repo(&root);
}

#[test]
fn fixture_cleanup_keeps_unproven_or_locked_containment() {
    let root = temp_repo();
    let lifecycle = root.join(".lifecycle-unproven");
    fs::create_dir(&lifecycle).unwrap();
    fs::write(lifecycle.join("lease"), b"").unwrap();
    fs::write(lifecycle.join("launch.json"), b"unverified launch evidence").unwrap();
    assert!(!hold_finished_leases(&root, &mut Vec::new()).unwrap());
    fs::write(lifecycle.join("retired"), b"invalid").unwrap();
    assert!(!hold_finished_leases(&root, &mut Vec::new()).unwrap());
    fs::write(lifecycle.join("retired"), b"retired-v2\n").unwrap();
    assert_live_lease_blocks_cleanup(&root, &lifecycle);
    let mut leases = Vec::new();
    assert!(hold_finished_leases(&root, &mut leases).unwrap());
    drop(leases);
    remove_quiescent_repo(&root);
}

fn configured_repo() -> (PathBuf, PathBuf, String) {
    // Leave a quiescent window after recovery.
    let (root, config) = leader_repo(5_000);
    let previous = generation(&root);
    fs::write(
        root.join("pending.py"),
        "def pending_symbol():\n    return 2\n",
    )
    .unwrap();
    (root, config, previous)
}

fn assert_generation(root: &Path, previous: &str) {
    let active = generation(root);
    assert_eq!(active, previous);
}

#[test]
fn verified_abandoned_guardian_is_terminated_before_automatic_refresh() {
    let (root, config, previous) = configured_repo();
    // On macOS this can use /var while runtime discovery uses /private/var.
    // Equivalent private directory aliases must not strand empty containment.
    let workspace = root.join(".codebaseGraph/storage/workers/worker-orphan");
    let lifecycle = workspace.join(".lifecycle-owned");
    fs::create_dir_all(&lifecycle).unwrap();
    fs::write(lifecycle.join("lease"), b"").unwrap();
    let descriptor = json!({
        "version":2,"build_id":random_hex(),"lifecycle_dir":lifecycle,
        "endpoint":"","nonce":random_hex(),"worker_pid":0,"guardian_pid":0,
        "proof":{"kind":"pending"}
    });
    let launch_path = lifecycle.join("launch.json");
    fs::write(
        &launch_path,
        serde_json::to_vec(&json!({"descriptor":descriptor,"spec":{
        "program":binary(),"args":vec![std::ffi::OsString::from("__codebase_graph_internal"),std::ffi::OsString::from("not-started")],
            "workspace":workspace,"stderr_path":workspace.join("stderr.log"),"stdout":"Null",
            "parent_rss_pid":null
        }}))
        .unwrap(),
    )
    .unwrap();
    let mut command = Command::new(binary());
    command
        .args(["__codebase_graph_internal", "build-guardian-v2"])
        .arg(&launch_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    Err(std::io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
    }
    let mut guardian = ChildGuard(command.spawn().unwrap());
    // Keep owner authority alive deliberately: only authenticated recovery by
    // the new exclusive worker-lock holder may end this abandoned startup.
    let owner_pipe = guardian.0.stdin.take().unwrap();
    let mut ready = Value::Null;
    wait_until("abandoned guardian never established containment", || {
        if let Some(value) = read_json_when_present(&lifecycle.join("ready.json")) {
            ready = value;
            true
        } else {
            false
        }
    });
    let worker = ready["worker_pid"].as_u64().unwrap() as u32;
    assert!(alive(worker));
    fs::write(
        root.join(".codebaseGraph/storage/worker.json"),
        serde_json::to_vec(&ready).unwrap(),
    )
    .unwrap();
    assert_generation(&root, &previous);
    let (server, mut session) = start_stdio(&config, &root, &[]);

    wait_until("verified abandoned worker survived recovery", || {
        !alive(worker)
    });
    wait_for_current_symbol(&mut session, "pending_symbol", "pending.py");
    assert!(guardian.0.wait().unwrap().success());
    drop(owner_pipe);
    fs::write(
        root.join("follow_up.py"),
        "def following_symbol():\n    return 3\n",
    )
    .unwrap();
    wait_for_current_symbol(&mut session, "following_symbol", "follow_up.py");
    drop(server);
    remove_quiescent_repo(&root);
}

fn owner_exit_at_start_boundary(environment: &str, marker_name: &str, has_state: bool) {
    let (root, config, previous) = configured_repo();
    let barrier = root.join("start-barrier");
    fs::create_dir(&barrier).unwrap();
    let (server, _session) =
        start_stdio_with_env(&config, &root, &[], &[(environment, barrier.as_path())]);
    let mut marker = Value::Null;
    wait_until(
        "build did not reach its deterministic startup boundary",
        || {
            if let Some(value) = read_json_when_present(&barrier.join(marker_name)) {
                marker = value;
                true
            } else {
                false
            }
        },
    );
    let state_path = root.join(".codebaseGraph/storage/worker.json");
    assert_eq!(state_path.exists(), has_state);
    #[cfg(unix)]
    if has_state {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&state_path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let descriptor = if has_state {
        read_json_when_present(&state_path).unwrap()
    } else {
        marker
    };
    let lifecycle = PathBuf::from(descriptor["lifecycle_dir"].as_str().unwrap());
    let worker = descriptor["worker_pid"].as_u64().unwrap() as u32;
    assert!(alive(worker));
    assert!(
        lifecycle.exists(),
        "live startup lease was deleted before owner exit"
    );
    assert_generation(&root, &previous);
    drop(server);
    wait_until("gated worker escaped after owner termination", || {
        !alive(worker)
    });
    let (server, mut session) = start_stdio(&config, &root, &[]);

    wait_for_current_symbol(&mut session, "pending_symbol", "pending.py");
    drop(server);
    remove_quiescent_repo(&root);
}

#[test]
fn owner_exit_before_guardian_readiness_cleans_gated_tree() {
    owner_exit_at_start_boundary(
        "CODEBASE_GRAPH_TEST_GUARDIAN_READY_BARRIER_DIR",
        "before-ready.json",
        false,
    );
}

#[test]
fn owner_exit_after_state_before_start_cleans_gated_tree() {
    owner_exit_at_start_boundary(
        "CODEBASE_GRAPH_TEST_WORKER_START_BARRIER_DIR",
        "state-persisted.json",
        true,
    );
}

#[test]
fn standalone_owner_loss_preserves_candidate_while_guardian_is_unavailable() {
    let (root, config, previous) = configured_repo();
    let barrier = root.join("standalone-barrier");
    fs::create_dir(&barrier).unwrap();
    let error_path = root.join("standalone.stderr");
    let mut build = ChildGuard(
        Command::new(binary())
            .current_dir(&root)
            .args([
                "build",
                "--repo-root",
                root.to_str().unwrap(),
                "--mode",
                "full",
                "--json",
            ])
            .env("CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR", &barrier)
            .env(
                "CODEBASE_GRAPH_TEST_PHASE_EXE",
                std::env::current_exe().unwrap(),
            )
            .stdout(Stdio::null())
            .stderr(Stdio::from(fs::File::create(&error_path).unwrap()))
            .spawn()
            .unwrap(),
    );
    let mut phase = Value::Null;
    wait_until("standalone loader did not reach its ready barrier", || {
        for entry in fs::read_dir(&barrier).unwrap().flatten() {
            if let Some(value) = read_json_when_present(&entry.path()) {
                if value["request_path"].is_string() {
                    phase = value;
                    return true;
                }
            }
        }
        false
    });
    let request_path = PathBuf::from(phase["request_path"].as_str().unwrap());
    let request = read_json_when_present(&request_path).unwrap();
    assert_eq!(request["version"], 2);
    let candidate_parent = request_path.parent().unwrap().to_path_buf();
    assert!(candidate_parent.starts_with(
        root.canonicalize()
            .unwrap()
            .join(".codebaseGraph/storage/workers")
    ));
    let phase_pid = phase["pid"].as_u64().unwrap() as u32;
    struct ResumeOwned(Vec<u32>);
    impl Drop for ResumeOwned {
        fn drop(&mut self) {
            for pid in &self.0 {
                resume(*pid);
            }
        }
    }
    let (_, descriptor) = find_json(&candidate_parent, "ready.json").unwrap();
    let lifecycle = PathBuf::from(descriptor["lifecycle_dir"].as_str().unwrap());
    let guardian_pid = descriptor["guardian_pid"].as_u64().unwrap() as u32;
    let mut paused = ResumeOwned(Vec::new());
    pause(phase_pid);
    paused.0.push(phase_pid);
    pause(guardian_pid);
    paused.0.push(guardian_pid);
    terminate(build.0.id());
    let mut result = None;
    wait_until(
        "standalone owner did not exit at the injected failure",
        || {
            result = build.0.try_wait().unwrap();
            result.is_some()
        },
    );
    assert!(!result.unwrap().success());
    assert!(alive(phase_pid));
    assert!(
        candidate_parent.is_dir(),
        "abort deleted a possibly live candidate"
    );
    assert!(request_path.is_file(), "abort deleted the loader request");
    assert!(lifecycle.is_dir(), "abort deleted containment evidence");
    assert_generation(&root, &previous);

    let retry = Command::new(binary())
        .current_dir(&root)
        .args(["build", "--repo-root", root.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        !retry.status.success(),
        "a new build overlapped unknown standalone containment"
    );
    assert!(String::from_utf8_lossy(&retry.stderr).contains("containment_unknown"));
    assert!(candidate_parent.is_dir());
    assert!(request_path.is_file());

    let (server, mut session) = start_stdio(&config, &root, &[]);

    let mut blocked = Value::Null;
    wait_until("automatic refresh did not retain its blocked work", || {
        blocked = session.health();
        blocked["refresh"]["pending"] == true
            && blocked["refresh"]["last_error"]
                .as_str()
                .is_some_and(|error| error.contains("containment_unknown"))
    });
    assert!(session
        .search_paths("initial_symbol")
        .iter()
        .any(|path| path == "initial.py"));
    assert_generation(&root, &previous);
    fs::write(barrier.join("CONTINUE"), b"continue\n").unwrap();
    drop(paused);
    wait_until(
        "resumed guardian did not clean the abandoned standalone loader",
        || !alive(phase_pid),
    );
    wait_for_current_symbol(&mut session, "pending_symbol", "pending.py");
    drop(server);
    remove_quiescent_repo(&root);
}

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    barrier: PathBuf,
    previous_generation: String,
    server: Option<ChildGuard>,
    session: McpSession,
    descriptor: Value,
    phase_pid: u32,
    paused: Vec<u32>,
}

impl Fixture {
    fn restart_server(&mut self) {
        let (server, session) = start_stdio_with_env(
            &self.config,
            &self.root,
            &[],
            &[(
                "CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR",
                self.barrier.as_path(),
            )],
        );
        self.server = Some(server);
        self.session = session;
    }

    fn new(timing: bool) -> Self {
        let (root, config) = leader_repo(100);
        let previous_generation = generation(&root);
        let barrier = root.join("phase-barrier");
        fs::create_dir(&barrier).unwrap();
        let timing_dir = root.join("phase-timing");
        let mut environment = vec![("CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR", barrier.as_path())];
        if timing {
            environment.push(("CODEBASE_GRAPH_PHASE_TIMING_DIR", timing_dir.as_path()));
        }
        let (server, session) = start_stdio_with_env(&config, &root, &[], &environment);

        // Start the faulted build only after client setup is complete, so its
        // bounded native barrier cannot expire while MCP is initializing.
        fs::write(
            root.join("pending.py"),
            "def pending_symbol():\n    return 2\n",
        )
        .unwrap();
        let mut phase_pid = 0;
        wait_until(
            "contained worker descendant did not reach its ready barrier",
            || {
                for entry in fs::read_dir(&barrier).unwrap() {
                    let path = entry.unwrap().path();
                    if path
                        .extension()
                        .is_some_and(|extension| extension == "json")
                        && !path.to_string_lossy().ends_with(".memory.json")
                    {
                        let value: Value =
                            serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
                        phase_pid = value["pid"].as_u64().unwrap() as u32;
                        let request_path =
                            fs::canonicalize(value["request_path"].as_str().unwrap()).unwrap();
                        assert!(request_path.starts_with(fs::canonicalize(&root).unwrap()));
                        return true;
                    }
                }
                false
            },
        );
        let descriptor: Value = serde_json::from_slice(
            &fs::read(root.join(".codebaseGraph/storage/worker.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(descriptor["version"], 2);
        assert!(alive(phase_pid));
        assert_ne!(descriptor["worker_pid"], phase_pid);
        Self {
            root,
            config,
            barrier,
            previous_generation,
            server: Some(server),
            session,
            descriptor,
            phase_pid,
            paused: Vec::new(),
        }
    }
    fn worker(&self) -> u32 {
        self.descriptor["worker_pid"].as_u64().unwrap() as u32
    }
    fn guardian(&self) -> u32 {
        self.descriptor["guardian_pid"].as_u64().unwrap() as u32
    }
    fn recovery_evidence(&self) -> (PathBuf, Vec<u8>, PathBuf) {
        let state = self.root.join(".codebaseGraph/storage/worker.json");
        let descriptor = fs::read(&state).unwrap();
        let lifecycle = Path::new(self.descriptor["lifecycle_dir"].as_str().unwrap());
        (state, descriptor, lifecycle.parent().unwrap().to_path_buf())
    }
    fn pause(&mut self, pid: u32) {
        pause(pid);
        self.paused.push(pid);
    }
    fn unchanged(&self) {
        let active = generation(&self.root);
        assert_eq!(active, self.previous_generation);
    }
    fn release(&self) {
        fs::write(self.barrier.join("CONTINUE"), b"continue\n").unwrap();
    }
    fn verify_recovery(&mut self) {
        self.release();
        let recovered = wait_for_current_symbol(&mut self.session, "pending_symbol", "pending.py");
        assert_recovered_refresh(&recovered);
        fs::write(
            self.root.join("follow_up.py"),
            "def following_symbol():\n    return 3\n",
        )
        .unwrap();
        let followed =
            wait_for_current_symbol(&mut self.session, "following_symbol", "follow_up.py");
        assert_recovered_refresh(&followed);
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Resuming a paused owned worker permits its parent-lifetime watchdog
        // to handle the deliberately lost-guardian fixture during unwinding.
        for pid in self.paused.drain(..) {
            resume(pid);
        }
        if let Some(mut server) = self.server.take() {
            if thread::panicking() {
                let _ = server.0.kill();
                let _ = server.0.wait();
                if let Some(stderr) = server.0.stderr.take() {
                    let mut diagnostics = String::new();
                    let _ = stderr.take(64 * 1024).read_to_string(&mut diagnostics);
                    eprintln!("failed lifecycle fixture stdio stderr:\n{diagnostics}");
                }
            }
        }
        let deadline = Instant::now() + Duration::from_secs(6);
        while alive(self.phase_pid) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        if thread::panicking() {
            eprintln!("retained failed lifecycle fixture: {}", self.root.display());
        } else if !alive(self.phase_pid) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

#[test]
fn paused_database_loader_exits_after_outer_worker_failure_and_refresh_recovers() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    terminate(fixture.worker());
    wait_until("paused loader survived termination of its worker", || {
        !alive(fixture.phase_pid)
    });
    fixture.paused.clear();
    fixture.unchanged();
    fixture.verify_recovery();
}

#[test]
fn manual_publication_waits_for_failed_phase_tree_to_exit() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    fixture.unchanged();
    assert!(fixture
        .session
        .search_paths("initial_symbol")
        .iter()
        .any(|path| path == "initial.py"));
    let worker = fixture.worker();
    let mut manual = ManualBuild::start(&fixture.root);
    terminate(worker);

    let deadline = Instant::now() + publication_wait_timeout();
    let mut released = false;
    let mut published = false;
    let mut manual_finished = false;
    let mut last_active = String::new();
    while Instant::now() < deadline {
        if !released && !alive(fixture.phase_pid) {
            fixture.paused.clear();
            // A competing automatic retry may own the writer next. Once the
            // original phase has exited, let that retry pass its own barrier.
            fixture.release();
            released = true;
        }
        {
            last_active = generation(&fixture.root);
            if last_active != fixture.previous_generation {
                assert!(!alive(fixture.phase_pid),
                    "publication preceded failed phase exit; phase_pid={}, active={last_active}, {}",
                    fixture.phase_pid, manual.diagnostics());
                published = true;
            }
        }
        if !manual_finished {
            if let Some(status) = manual.poll() {
                manual.assert_success(status);
                manual_finished = true;
            }
        }
        if released && published && manual_finished {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(released && published && manual_finished,
        "manual publication recovery timed out; phase_pid={}, worker_pid={worker}, phase_exited={released}, published={published}, manual_finished={manual_finished}, active={last_active}, {}",
        fixture.phase_pid, manual.diagnostics());
    assert!(!alive(worker), "failed worker survived manual publication");
    fixture.verify_recovery();
}

#[test]
fn authenticated_cancellation_cleans_loader_and_retries_pending_edit() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    verify_bounded_control_channel(&fixture.descriptor);
    let rejected = control(&fixture.descriptor, "CANCEL test", &random_hex());
    assert_eq!(rejected.trim(), "ERR");
    assert!(alive(fixture.phase_pid));
    let reply = control(
        &fixture.descriptor,
        "CANCEL regression",
        fixture.descriptor["nonce"].as_str().unwrap(),
    );
    assert_eq!(reply.trim(), "OK");
    wait_until("cancelled loader remained alive", || {
        !alive(fixture.phase_pid)
    });
    fixture.paused.clear();
    fixture.unchanged();
    fixture.verify_recovery();
}

#[test]
fn loader_allocation_is_observed_without_resource_budget_cancellation() {
    let mut fixture = Fixture::new(false);
    let allocation = fixture
        .barrier
        .join(format!("ALLOCATE_BYTES-{}", fixture.phase_pid));
    fs::write(&allocation, (8_u64 * 1024 * 1024).to_string()).unwrap();
    let ready = fixture
        .barrier
        .join(format!("phase-{}.memory.json", fixture.phase_pid));
    wait_until(
        "native loader did not acknowledge its fixture-owned allocation",
        || ready.is_file(),
    );
    assert!(alive(fixture.phase_pid));
    fixture.unchanged();
    let health = fixture.session.health();
    assert!(!health["refresh"]["last_error"]
        .as_str()
        .unwrap_or("")
        .contains("memory_budget_exceeded"));
    fs::remove_file(allocation).unwrap();
    fixture.verify_recovery();
}

#[test]
fn owner_exit_cleans_paused_worker_and_loader_before_recovery() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    fixture.pause(fixture.worker());
    let worker = fixture.worker();
    fixture.server.take();
    wait_until("owner exit did not clean its stopped build tree", || {
        !alive(worker) && !alive(fixture.phase_pid)
    });
    fixture.paused.clear();
    fixture.unchanged();
    fixture.release();
    fixture.restart_server();
    fixture.verify_recovery();
}

#[test]
fn interrupted_worker_keeps_descriptor_until_workspace_lease_is_released() {
    use fs2::FileExt;
    let mut fixture = Fixture::new(false);
    let worker = fixture.worker();
    fixture.server.take();
    wait_until("owner exit did not empty worker containment", || {
        !alive(worker) && !alive(fixture.phase_pid)
    });
    let (state, descriptor, workspace) = fixture.recovery_evidence();
    let lease = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(workspace.join("lease.lock"))
        .unwrap();
    lease.try_lock_exclusive().unwrap();
    let retry = Command::new(binary())
        .current_dir(&fixture.root)
        .args([
            "build",
            "--repo-root",
            fixture.root.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        !retry.status.success(),
        "replacement bypassed the busy workspace"
    );
    assert!(String::from_utf8_lossy(&retry.stderr).contains("worker workspace recovery pending"));
    assert_eq!(fs::read(&state).unwrap(), descriptor);
    assert!(workspace.join("request.json").is_file());
    fixture.unchanged();
    drop(lease);
    fixture.release();
    fixture.restart_server();
    fixture.verify_recovery();
    assert!(!workspace.exists(), "interrupted workspace was stranded");
}

#[test]
fn completed_worker_keeps_descriptor_through_startup_gate_contention() {
    let mut fixture = Fixture::new(false);
    let storage = fixture.root.join(".codebaseGraph/storage");
    let gate = fs::File::open(storage.join(".workspace-startup.lock")).unwrap();
    fs2::FileExt::try_lock_shared(&gate).unwrap();
    let (state, descriptor, workspace) = fixture.recovery_evidence();
    fixture.release();
    let health = wait_for_current_symbol(&mut fixture.session, "pending_symbol", "pending.py");
    assert_recovered_refresh(&health);
    assert_eq!(fs::read(&state).unwrap(), descriptor);
    let mut retry = ManualBuild::start(&fixture.root);
    wait_until("busy gate blocked the retry indefinitely", || {
        retry.poll().is_some()
    });
    assert!(!retry.poll().unwrap().success(), "{}", retry.diagnostics());
    assert!(retry
        .diagnostics()
        .contains("worker workspace recovery pending"));
    assert_eq!(fs::read(&state).unwrap(), descriptor);
    assert!(workspace.join("request.json").is_file());
    drop(gate);
    fixture.verify_recovery();
    assert!(!workspace.exists(), "completed workspace was stranded");
}

#[test]
fn unavailable_guardian_preserves_paused_tree_evidence_until_emptiness_is_proven() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    fixture.pause(fixture.worker());
    fixture.pause(fixture.guardian());
    fixture.server.take();
    fixture.restart_server();
    let mut blocked = Value::Null;
    wait_until("lost guardian did not expose unknown containment", || {
        blocked = fixture.session.health();
        blocked["refresh"]["pending"] == true
            && blocked["refresh"]["last_error"]
                .as_str()
                .is_some_and(|error| error.contains("containment_unknown"))
    });
    let retained: Value = serde_json::from_slice(
        &fs::read(fixture.root.join(".codebaseGraph/storage/worker.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(retained["build_id"], fixture.descriptor["build_id"]);
    assert!(Path::new(retained["lifecycle_dir"].as_str().unwrap()).exists());
    assert!(alive(fixture.phase_pid));
    fixture.unchanged();
    fixture.release();
    resume(fixture.guardian());
    wait_until("resumed guardian did not close its abandoned tree", || {
        !alive(fixture.phase_pid)
    });
    fixture.paused.clear();
    fixture.verify_recovery();
}

#[test]
fn missing_guardian_closes_the_build_tree_and_automatic_refresh_retries() {
    let mut fixture = Fixture::new(false);
    fixture.pause(fixture.phase_pid);
    fixture.pause(fixture.worker());
    let worker = fixture.worker();
    terminate(fixture.guardian());
    wait_until(
        "guardian loss left contained native processes alive",
        || !alive(worker) && !alive(fixture.phase_pid),
    );
    fixture.paused.clear();
    fixture.unchanged();
    fixture.verify_recovery();
}

#[cfg(target_os = "macos")]
#[test]
fn timing_wrapper_keeps_loader_in_build_containment() {
    let mut fixture = Fixture::new(true);
    fixture.pause(fixture.phase_pid);
    terminate(fixture.worker());
    wait_until("timing-wrapped loader escaped containment", || {
        !alive(fixture.phase_pid)
    });
    fixture.paused.clear();
    fixture.unchanged();
    fixture.verify_recovery();
    assert!(fs::read_dir(fixture.root.join("phase-timing"))
        .unwrap()
        .next()
        .is_some());
}

fn assert_live_lease_blocks_cleanup(root: &Path, lifecycle: &Path) {
    use fs2::FileExt;
    let live = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    live.lock_exclusive().unwrap();
    assert!(!hold_finished_leases(root, &mut Vec::new()).unwrap());
    drop(live);
}
