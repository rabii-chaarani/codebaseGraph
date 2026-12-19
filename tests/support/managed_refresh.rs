use super::*;

fn start(interval: u64) -> (PathBuf, ChildGuard, McpSession) {
    let root = temp_repo();
    fs::write(root.join("a.py"), "def original():\n    pass\n").unwrap();
    fs::write(root.join("b.py"), "def other():\n    pass\n").unwrap();
    let state = root.join(".codebaseGraph");
    fs::create_dir(&state).unwrap();
    let config = state.join("config.json");
    fs::write(
        &config,
        json!({"schema_version":3,"repo_root":root}).to_string(),
    )
    .unwrap();
    set_config(
        &config,
        ConfigSettings {
            policy: "leader",
            backend: "poll",
            interval_ms: interval,
            spill_chunk_mib: 32,
            max_parallelism: 1,
            exclude: &[],
        },
    );
    let build = Command::new(binary())
        .current_dir(&root)
        .args(["build", "--mode", "full", "--repo-root"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let (server, mut session) = start_stdio(&config, &root, &[]);
    wait_for(&mut session, |h| {
        h["refresh"]["deduplicated_refresh_count"]
            .as_u64()
            .unwrap_or_default()
            > 0
    });
    (root, server, session)
}

fn wait_for(session: &mut McpSession, ready: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + publication_wait_timeout();
    loop {
        let h = session.health();
        if reconciliation_is_ready(&h) && ready(&h) {
            return h;
        }
        assert!(Instant::now() < deadline, "{h}");
        thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn managed_refresh_never_creates_direct_locks() {
    let (root, _server, _session) = start(120_000);
    assert_managed_only(&root);
}

fn assert_managed_only(root: &Path) {
    let generations = root.join(".codebaseGraph/storage/generations");
    for entry in fs::read_dir(generations).unwrap() {
        for file in fs::read_dir(entry.unwrap().path()).unwrap() {
            let name = file.unwrap().file_name();
            assert!(
                !name.to_string_lossy().starts_with(".direct-publish-"),
                "{name:?}"
            );
        }
    }
}

#[test]
fn idle_reconciliations_do_not_accumulate_workspaces() {
    let (root, _server, mut session) = start(1000);
    let n = session.health()["refresh"]["deduplicated_refresh_count"]
        .as_u64()
        .unwrap();
    wait_for(&mut session, |h| {
        h["refresh"]["deduplicated_refresh_count"].as_u64().unwrap() >= n + 2
    });
    for (dir, prefix, allowed) in [("runs", "run-", 1), ("workers", "worker-", 0)] {
        let path = root.join(".codebaseGraph/storage").join(dir);
        if !path.try_exists().unwrap() {
            continue;
        }
        let count = fs::read_dir(path)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(prefix)
            })
            .count();
        assert!(count <= allowed, "{count} {dir} after idle reconciliation");
    }
}

#[test]
fn event_refresh_checks_changes_outside_event_paths() {
    let (root, _server, mut session) = start(300_000);
    let stamp = session.health()["refresh"]["last_refresh_unix_ms"].clone();
    let a = root.join("a.py");
    let modified = fs::metadata(&a).unwrap().modified().unwrap();
    let replacement = root.join("replacement.tmp");
    fs::write(&replacement, "def replaced():\n    pass\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&replacement)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    fs::rename(replacement, a).unwrap();
    fs::File::options()
        .write(true)
        .open(root.join("b.py"))
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(3))
        .unwrap();
    wait_for(&mut session, |h| {
        h["refresh"]["last_refresh_unix_ms"] != stamp
    });
    assert_managed_only(&root);
    assert!(session.search_paths("replaced").iter().any(|p| p == "a.py"));
}
