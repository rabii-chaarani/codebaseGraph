use super::*;
fn contained_child_for_exit_probe() -> (PathBuf, Contained) {
    let dir = std::env::temp_dir().join(format!("graph-native-exit-{}", random_id().unwrap()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("writers.fifo");
    let encoded = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(encoded.as_ptr(), 0o600) }, 0);
    let fifo = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(&path)
        .unwrap();
    let writer = OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(&path)
        .unwrap();
    let metadata = fifo.metadata().unwrap();
    // Isolate the real native peek/teardown boundary using an actual owned
    // process group and FIFO; no serialized PID is adopted as authority.
    let mut child = Command::new("/bin/sh")
        .args(["-c", "read command; exit 7"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let gate = child.stdin.take();
    let proof = BuildDescriptorV2 {
        version: 2,
        build_id: "native-exit-probe".into(),
        lifecycle_dir: dir.clone(),
        endpoint: String::new(),
        nonce: String::new(),
        worker_pid: child.id(),
        guardian_pid: 0,
        proof: ContainmentProof::UnixFifo {
            path,
            device: metadata.dev(),
            inode: metadata.ino(),
        },
    };
    let mut lifetime_pipe = [-1; 2];
    assert_eq!(unsafe { libc::pipe(lifetime_pipe.as_mut_ptr()) }, 0);
    let lifetime_reader = unsafe { File::from_raw_fd(lifetime_pipe[0]) };
    let lifetime = unsafe { File::from_raw_fd(lifetime_pipe[1]) };
    drop(lifetime_reader);
    (
        dir,
        Contained {
            child,
            gate,
            fifo,
            writer: Some(writer),
            proof,
            _lifetime_writer: lifetime,
            teardown_attempted: false,
        },
    )
}

#[test]
fn stopped_owned_child_is_not_an_exit_and_resume_or_cancellation_still_completes() {
    use std::os::unix::process::ExitStatusExt;
    for cancel in [false, true] {
        let (dir, mut child) = contained_child_for_exit_probe();
        assert_eq!(unsafe { libc::kill(child.id() as i32, libc::SIGSTOP) }, 0);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
            assert_eq!(
                unsafe {
                    libc::waitid(
                        libc::P_PID,
                        child.id() as libc::id_t,
                        info.as_mut_ptr(),
                        libc::WSTOPPED | libc::WNOHANG | libc::WNOWAIT,
                    )
                },
                0
            );
            let info = unsafe { info.assume_init() };
            if info.si_code == libc::CLD_STOPPED {
                break;
            }
            assert!(Instant::now() < deadline, "owned child did not stop");
            thread::sleep(Duration::from_millis(5));
        }
        for _ in 0..3 {
            assert!(!child.exited().unwrap(), "stopped child reported exited");
        }
        if cancel {
            let status = child.teardown(Instant::now() + DEADLINE).unwrap();
            assert_eq!(status.signal(), Some(libc::SIGKILL));
        } else {
            assert_eq!(unsafe { libc::kill(child.id() as i32, libc::SIGCONT) }, 0);
            child.gate.as_mut().unwrap().write_all(b"finish\n").unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !child.exited().unwrap() {
                assert!(Instant::now() < deadline, "resumed child did not exit");
                thread::sleep(Duration::from_millis(5));
            }
            // Repeated peeks must not consume the owned child's status.
            for _ in 0..3 {
                assert!(child.exited().unwrap());
            }
            let status = child.teardown(Instant::now() + DEADLINE).unwrap();
            assert_eq!(status.code(), Some(7));
        }
        drop(child);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn absent_proof_never_establishes_emptiness() {
    let d = BuildDescriptorV2 {
        version: 2,
        build_id: "missing".into(),
        lifecycle_dir: PathBuf::new(),
        endpoint: String::new(),
        nonce: String::new(),
        worker_pid: 1,
        guardian_pid: 1,
        proof: ContainmentProof::UnixFifo {
            path: PathBuf::from("/definitely-missing-codebase-graph-fifo"),
            device: 0,
            inode: 0,
        },
    };
    assert!(!recover_empty(&d).unwrap());
}
#[test]
fn recovery_rejects_regular_files_symlinks_and_replaced_fifo_identity() {
    let dir = std::env::temp_dir().join(format!("graph-fifo-proof-{}", random_id().unwrap()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("proof");
    fs::write(&path, b"").unwrap();
    let metadata = fs::metadata(&path).unwrap();
    let mut d = BuildDescriptorV2 {
        version: 2,
        build_id: "test".into(),
        lifecycle_dir: dir.clone(),
        endpoint: String::new(),
        nonce: String::new(),
        worker_pid: 1,
        guardian_pid: 1,
        proof: ContainmentProof::UnixFifo {
            path: path.clone(),
            device: metadata.dev(),
            inode: metadata.ino(),
        },
    };
    assert!(!recover_empty(&d).unwrap());
    fs::remove_file(&path).unwrap();
    let fifo = dir.join("fifo");
    let c = CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    std::os::unix::fs::symlink(&fifo, &path).unwrap();
    let metadata = fs::metadata(&fifo).unwrap();
    d.proof = ContainmentProof::UnixFifo {
        path: path.clone(),
        device: metadata.dev(),
        inode: metadata.ino(),
    };
    assert!(!recover_empty(&d).unwrap());
    d.proof = ContainmentProof::UnixFifo {
        path: fifo.clone(),
        device: metadata.dev(),
        inode: metadata.ino().wrapping_add(1),
    };
    assert!(!recover_empty(&d).unwrap());
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn proof_without_ready_retains_live_writers_then_allows_empty_recovery() {
    let dir = std::env::temp_dir().join(format!("graph-startup-proof-{}", random_id().unwrap()));
    let lifecycle = dir.join(".lifecycle-test");
    fs::create_dir_all(&lifecycle).unwrap();
    let path = lifecycle.join("writers.fifo");
    let c = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    let reader = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(&path)
        .unwrap();
    let writer = OpenOptions::new().write(true).open(&path).unwrap();
    let metadata = reader.metadata().unwrap();
    let d = BuildDescriptorV2 {
        version: 2,
        build_id: "startup".into(),
        lifecycle_dir: lifecycle.clone(),
        endpoint: String::new(),
        nonce: String::new(),
        worker_pid: 1,
        guardian_pid: 1,
        proof: ContainmentProof::UnixFifo {
            path: path.clone(),
            device: metadata.dev(),
            inode: metadata.ino(),
        },
    };
    OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    write_json(&lifecycle.join("proof.json"), &d).unwrap();
    assert!(!cleanup_if_inactive(&dir).unwrap());
    drop(writer);
    assert!(cleanup_if_inactive(&dir).unwrap());
    drop(reader);
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn fifo_writer_controls_empty_proof() {
    let dir = std::env::temp_dir().join(format!("graph-fifo-{}", random_id().unwrap()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("proof");
    let c = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    let mut reader = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(&path)
        .unwrap();
    let writer = OpenOptions::new().write(true).open(&path).unwrap();
    assert!(!fifo_empty(&mut reader).unwrap());
    drop(writer);
    assert!(fifo_empty(&mut reader).unwrap());
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn lifetime_pipe_has_close_on_exec() {
    let (r, w) = lifetime::pipe().unwrap();
    for f in [r, w] {
        let flags = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_GETFD) };
        assert!(flags >= 0);
        assert_ne!(flags & libc::FD_CLOEXEC, 0);
    }
}

#[test]
fn exit_requires_terminal_code_and_pid() {
    assert!(!exit::is_exit(0, libc::CLD_EXITED));
    assert!(!exit::is_exit(1, libc::CLD_STOPPED));
    assert!(exit::is_exit(1, libc::CLD_KILLED));
}

#[test]
fn read_descriptor_is_not_a_writer() {
    let (reader, _writer) = lifetime::pipe().unwrap();
    assert!(writer::verify(reader.as_raw_fd(), 0, 0)
        .unwrap_err()
        .contains("not a writer"));
}
