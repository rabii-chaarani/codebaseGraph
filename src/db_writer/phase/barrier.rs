use super::*;
pub(super) fn wait_for_test_phase_barrier(request_path: &Path) -> Result<(), String> {
    let Some(directory) = std::env::var_os("CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR") else {
        return Ok(());
    };
    let directory = PathBuf::from(directory);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("failed to create test phase barrier: {error}"))?;
    let pid = std::process::id();
    let readiness = serde_json::json!({ "pid": pid, "request_path": request_path });
    let ready_path = directory.join(format!("phase-{pid}.json"));
    let temporary_path = ready_path.with_extension("tmp");
    fs::write(&temporary_path, readiness.to_string())
        .and_then(|()| fs::rename(&temporary_path, &ready_path))
        .map_err(|error| format!("failed to write test phase barrier readiness: {error}"))?;

    wait(&directory, pid)
}
fn wait(directory: &Path, pid: u32) -> Result<(), String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut allocation = None;
    while !directory.join("CONTINUE").exists() {
        if allocation.is_none() {
            allocation = allocate_test_phase_memory(directory, pid)?;
        }
        // Keep touched pages live while the real guardian/phase RSS sampler
        // observes them. The hook never synthesizes a memory-budget result.
        std::hint::black_box(&allocation);
        if std::time::Instant::now() >= deadline {
            return Err(format!(
                "test phase barrier timed out waiting for {}",
                directory.join("CONTINUE").display()
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Ok(())
}
