use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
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
