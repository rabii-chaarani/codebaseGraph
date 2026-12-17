use super::*;

fn control_with_delayed_ack(
    command: &str,
) -> (Result<(), String>, usize, Control, Option<Control>) {
    use std::sync::atomic::AtomicUsize;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let nonce = random_id().unwrap();
    let server_nonce = nonce.clone();
    let commits = Arc::new(AtomicUsize::new(0));
    let server_commits = commits.clone();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let request = serde_json::from_slice::<Control>(&read_frame(&mut stream).unwrap()).unwrap();
        assert_eq!(request.nonce, server_nonce);
        if request.command == "START" {
            server_commits.fetch_add(1, Ordering::SeqCst);
        }

        listener.set_nonblocking(true).unwrap();
        thread::sleep(Duration::from_millis(350));
        let second = match listener.accept() {
            Ok((mut stream, _)) => {
                let request =
                    serde_json::from_slice::<Control>(&read_frame(&mut stream).unwrap()).unwrap();
                if request.command == "START" {
                    server_commits.fetch_add(1, Ordering::SeqCst);
                }
                Some(request)
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => None,
            Err(error) => panic!("failed to check for a repeated control request: {error}"),
        };
        let _ = stream.write_all(b"OK\n");
        (request, second)
    });
    let descriptor = BuildDescriptorV2 {
        version: 2,
        build_id: "delayed-ack".into(),
        lifecycle_dir: PathBuf::new(),
        endpoint: address.to_string(),
        nonce,
        worker_pid: 0,
        guardian_pid: 0,
        proof: ContainmentProof::Pending,
    };
    let result = control(&descriptor, command);
    let (request, second) = server.join().unwrap();
    (result, commits.load(Ordering::SeqCst), request, second)
}

#[test]
fn start_accepts_delayed_ack_after_one_committed_request() {
    let (result, commits, request, second) = control_with_delayed_ack("START");

    assert_eq!(request.command, "START");
    assert_eq!(commits, 1);
    assert!(second.is_none(), "control sent a repeated request");
    assert!(
        result.is_ok(),
        "delayed START acknowledgement failed: {result:?}"
    );
}

#[test]
fn delayed_non_start_acknowledgements_keep_the_short_deadline() {
    for command in ["PING", "CANCEL timeout-test"] {
        let (result, commits, request, second) = control_with_delayed_ack(command);

        assert_eq!(request.command, command);
        assert_eq!(commits, 0);
        assert!(second.is_none(), "control sent a repeated request");
        assert!(
            result.is_err(),
            "delayed {command} acknowledgement unexpectedly succeeded"
        );
    }
}

#[test]
fn accepted_nonblocking_socket_is_normalized_for_control_frames() {
    #[cfg(unix)]
    fn is_nonblocking(socket: &TcpStream) -> bool {
        use std::os::fd::AsRawFd;
        let flags = unsafe { libc::fcntl(socket.as_raw_fd(), libc::F_GETFL) };
        assert_ne!(flags, -1);
        flags & libc::O_NONBLOCK != 0
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let mut client = TcpStream::connect(address).unwrap();
    client.write_all(b"ready\n").unwrap();
    let (mut socket, _) = listener.accept().unwrap();
    socket.set_nonblocking(true).unwrap();
    #[cfg(unix)]
    assert!(is_nonblocking(&socket));
    // Inspect the actual mode conversion instead of racing a delayed writer
    // against the production deadline. Negative tests retain that deadline.
    assert_eq!(
        read_control_frame_with_timeout(&mut socket, Duration::from_secs(2)).unwrap(),
        b"ready"
    );
    #[cfg(unix)]
    assert!(!is_nonblocking(&socket));
}
#[test]
fn slow_trickle_cannot_extend_control_frame_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let client = thread::spawn(move || {
        let mut socket = TcpStream::connect(address).unwrap();
        for _ in 0..40 {
            thread::sleep(Duration::from_millis(15));
            if socket.write_all(b"x").is_err() {
                break;
            }
        }
    });
    let (mut socket, _) = listener.accept().unwrap();
    let began = Instant::now();
    assert!(read_control_frame(&mut socket).is_err());
    assert!(began.elapsed() < Duration::from_millis(250));
    drop(socket);
    client.join().unwrap();
}
#[cfg(unix)]
#[test]
fn capability_json_is_private_at_creation_and_after_replacement() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("graph-private-json-{}", random_id().unwrap()));
    fs::create_dir(&root).unwrap();
    let path = root.join("state.json");
    write_private_json(&path, &serde_json::json!({"nonce":"secret"})).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    write_private_json(&path, &serde_json::json!({"nonce":"replacement"})).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn bounded_protocol_rejects_unterminated_control_frame() {
    let mut reader = std::io::Cursor::new(vec![b'x'; MAX_FRAME + 1]);
    assert!(read_frame(&mut reader)
        .unwrap_err()
        .contains("exceeds limit"));
}
#[test]
fn retired_startup_rejects_late_guardian_before_child_creation() {
    let dir = std::env::temp_dir().join(format!("graph-retired-{}", random_id().unwrap()));
    let lifecycle = dir.join(".lifecycle-test");
    fs::create_dir_all(&lifecycle).unwrap();
    OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    let descriptor = BuildDescriptorV2 {
        version: 2,
        build_id: "late".into(),
        lifecycle_dir: lifecycle.clone(),
        endpoint: String::new(),
        nonce: random_id().unwrap(),
        worker_pid: 0,
        guardian_pid: 0,
        proof: ContainmentProof::Pending,
    };
    let launch = Launch {
        workspace_startup: None,
        descriptor,
        spec: SpawnSpec {
            program: std::env::current_exe().unwrap(),
            guardian_executable: None,
            args: Vec::new(),
            workspace: dir.clone(),
            stderr_path: dir.join("stderr"),
            stdout: OutputMode::Null,
            parent_rss_pid: None,
        },
    };
    let path = lifecycle.join("launch.json");
    write_json(&path, &launch).unwrap();
    assert!(cleanup_if_inactive(&dir).unwrap());
    assert!(run_guardian(&path).unwrap_err().contains("retired"));
    assert!(!lifecycle.join("proof.json").exists());
    assert!(!lifecycle.join("ready.json").exists());
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn workspace_without_global_state_remains_protected_by_guardian_lease() {
    let dir = std::env::temp_dir().join(format!("graph-lifecycle-{}", random_id().unwrap()));
    let lifecycle = dir.join(".lifecycle-test");
    fs::create_dir_all(&lifecycle).unwrap();
    let lease = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    lease.lock_exclusive().unwrap();
    assert!(!cleanup_if_inactive(&dir).unwrap());
    drop(lease);
    // No proof was ever persisted, so retirement under the lease prevents
    // any late guardian from spawning after cleanup.
    assert!(cleanup_if_inactive(&dir).unwrap());
    assert!(lifecycle.join("retired").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn control_payload_rejects_oversized_commands() {
    assert!(control::payload(&random_id().unwrap(), &"a".repeat(MAX_FRAME)).is_err());
}

#[test]
fn private_json_stream_writes_exact_encoding() {
    let dir = std::env::temp_dir().join(random_id().unwrap());
    fs::create_dir(&dir).unwrap();
    let path = dir.join("value");
    write_private_json_new(&path, &42).unwrap();
    assert_eq!(fs::read(path).unwrap(), b"42");
    fs::remove_dir_all(dir).unwrap();
}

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

#[test]
fn internal_dispatch_requires_launch_path() {
    assert!(run_internal(&["build-guardian-v2".into()]).is_err());
}

#[test]
fn missing_launch_blocks_guardian() {
    let dir = std::env::temp_dir().join(random_id().unwrap());
    assert!(lease::check(&dir, &dir.join("launch.json")).is_err());
}

#[test]
fn windows_arguments_reject_embedded_nul() {
    assert!(windows_argument::quoted_units(vec![65, 0, 66]).is_err());
}

#[test]
fn windows_membership_requires_positive_confirmation() {
    assert!(windows_membership::membership(0).is_err());
    assert!(windows_membership::membership(1).is_ok());
}
