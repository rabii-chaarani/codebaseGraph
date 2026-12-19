use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "codebase-graph-watch-storage-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn repo(&self) -> PathBuf {
        self.0.join("repo")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_cli(args: &[String], timeout: Duration) -> Output {
    run_cli_with_stdout(args, Stdio::piped(), timeout)
}

fn run_cli_with_stdout(args: &[String], stdout: Stdio, timeout: Duration) -> Output {
    let child = Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
        .args(args)
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .expect("start codebase-graph CLI");
    wait_for_exit(child, timeout)
}

fn run_cli_with_closed_stdout(args: &[String], timeout: Duration) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start codebase-graph CLI");
    drop(child.stdout.take());
    wait_for_exit(child, timeout)
}

fn wait_for_exit(mut child: Child, timeout: Duration) -> Output {
    let deadline = Instant::now() + timeout;
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let output = child.wait_with_output().unwrap();
            panic!(
                "codebase-graph timed out; stdout={} stderr={}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        thread::sleep(Duration::from_millis(20));
    }
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn cli_args(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_string()).collect()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn install_managed_repo(repo: &Path) {
    fs::create_dir_all(repo).unwrap();
    fs::write(repo.join("service.py"), "def helper():\n    return 1\n").unwrap();
    let output = run_cli_with_stdout(
        &cli_args(&[
            "install",
            "--repo-root",
            repo.to_str().unwrap(),
            "--mode",
            "full",
            "--mcp-client",
            "none",
            "--no-fts",
            "--json",
        ]),
        Stdio::null(),
        Duration::from_secs(90),
    );
    assert_success(&output);
}

#[test]
fn direct_cli_watch_once_releases_existing_destination_before_refresh() {
    let fixture = Fixture::new();
    let repo = fixture.repo();
    fs::create_dir_all(&repo).unwrap();
    fs::write(repo.join("service.py"), "def helper():\n    return 1\n").unwrap();
    let database = fixture.0.join("graph.db");
    let manifest = fixture.0.join("manifest.json");
    let build = run_cli_with_stdout(
        &cli_args(&[
            "build",
            "--source-root",
            repo.to_str().unwrap(),
            "--db",
            database.to_str().unwrap(),
            "--manifest",
            manifest.to_str().unwrap(),
            "--mode",
            "full",
            "--no-git",
            "--no-fts",
            "--json",
        ]),
        Stdio::null(),
        Duration::from_secs(90),
    );
    assert_success(&build);

    let watch = run_cli(
        &cli_args(&[
            "watch",
            "--source-root",
            repo.to_str().unwrap(),
            "--db",
            database.to_str().unwrap(),
            "--manifest",
            manifest.to_str().unwrap(),
            "--once",
            "--no-git",
            "--no-fts",
        ]),
        Duration::from_secs(90),
    );
    assert_success(&watch);
    assert!(String::from_utf8_lossy(&watch.stdout).contains("watch event=refreshed"));
}

#[test]
fn manual_watch_runs_maintenance_after_noop_and_failed_observer_attempts() {
    let fixture = Fixture::new();
    let repo = fixture.repo();
    install_managed_repo(&repo);
    let publication_selector = repo.join(".codebaseGraph/storage/artifacts/.publication.selector");
    let before_noop = fs::read(&publication_selector).ok();
    let noop = run_cli(
        &cli_args(&[
            "watch",
            "--repo-root",
            repo.to_str().unwrap(),
            "--once",
            "--no-git",
            "--no-fts",
        ]),
        Duration::from_secs(90),
    );
    assert_success(&noop);
    let after_noop = fs::read(&publication_selector).ok();
    assert_ne!(
        before_noop, after_noop,
        "manual no-op watch did not advance the maintenance publication selector"
    );

    let before_failed_observer = after_noop;
    let failed_observer = run_cli_with_closed_stdout(
        &cli_args(&[
            "watch",
            "--repo-root",
            repo.to_str().unwrap(),
            "--once",
            "--no-git",
            "--no-fts",
        ]),
        Duration::from_secs(90),
    );
    assert!(!failed_observer.status.success());
    assert!(
        fs::read(&publication_selector).ok() != before_failed_observer,
        "failed observer attempt did not schedule completion maintenance"
    );
}

#[test]
fn continuous_watch_does_not_retarget_maintenance_after_config_change() {
    let fixture = Fixture::new();
    let repo = fixture.repo();
    let other_repo = fixture.0.join("other-repo");
    install_managed_repo(&repo);
    install_managed_repo(&other_repo);

    let config_path = repo.join(".codebaseGraph/config.json");
    let original_config = fs::read(&config_path).unwrap();
    let mut retargeted_config: Value = serde_json::from_slice(&original_config).unwrap();
    let other_storage = other_repo.join(".codebaseGraph/storage");
    retargeted_config["storage_root"] = other_storage.to_string_lossy().into_owned().into();
    let other_selector = other_storage.join("artifacts/.publication.selector");
    let selector_before = fs::read(&other_selector).ok();

    let mut child = ChildGuard(
        Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
            .args([
                "watch",
                "--repo-root",
                repo.to_str().unwrap(),
                "--watch-backend",
                "poll",
                "--poll-ms",
                "100",
                "--debounce-ms",
                "75",
                "--no-git",
                "--no-fts",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start continuous watch"),
    );
    let stdout = child.0.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    let output_reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });

    let source = repo.join("service.py");
    let first_deadline = Instant::now() + Duration::from_secs(90);
    let first_event = loop {
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_secs(3))
            .unwrap();
        match receiver.recv_timeout(Duration::from_millis(250)) {
            Ok(line) => break line,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("watch exited before its initial refresh")
            }
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < first_deadline => continue,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("watch did not report the initial refresh")
            }
        }
    };
    assert!(first_event.contains("event=refreshed"), "{first_event}");

    fs::write(
        &config_path,
        serde_json::to_vec(&retargeted_config).unwrap(),
    )
    .unwrap();
    let error_deadline = Instant::now() + Duration::from_secs(90);
    let retarget_error = loop {
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_secs(3))
            .unwrap();
        match receiver.recv_timeout(Duration::from_millis(250)) {
            Ok(line) if line.contains("event=error") => break line,
            Ok(_) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("watch exited before reporting the retargeted refresh error")
            }
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < error_deadline => continue,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("watch did not report the retargeted refresh error")
            }
        }
    };
    assert!(
        retarget_error.contains("storage_root_changed"),
        "{retarget_error}"
    );
    assert_eq!(
        fs::read(&other_selector).ok(),
        selector_before,
        "manual watch maintenance touched the new storage root"
    );

    let _ = child.0.kill();
    let _ = child.0.wait();
    output_reader.join().unwrap();
}
