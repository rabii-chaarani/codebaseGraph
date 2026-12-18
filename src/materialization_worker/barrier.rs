#[cfg(debug_assertions)]
use super::*;
/// Deterministic fault boundary after durable recovery state and before START.
/// The release binary deliberately ignores all test barrier configuration.
pub(super) fn debug_worker_start_barrier(should_cancel: &impl Fn() -> bool) -> Result<(), String> {
    #[cfg(debug_assertions)]
    if let Some(directory) = std::env::var_os("CODEBASE_GRAPH_TEST_WORKER_START_BARRIER_DIR") {
        let directory = PathBuf::from(directory);
        fs::create_dir_all(&directory)
            .map_err(|error| format!("failed to create worker START barrier: {error}"))?;
        write_json_atomically(
            &directory.join("state-persisted.json"),
            &serde_json::json!({"owner_pid": std::process::id()}),
        )
        .map_err(|error| format!("failed to publish worker START barrier: {error}"))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            if should_cancel() || directory.join("CONTINUE").is_file() {
                return Ok(());
            }
            if std::time::Instant::now() >= deadline {
                return Err("materialization worker START barrier timed out".into());
            }
            thread::sleep(SUPERVISOR_CHECK_INTERVAL);
        }
    }
    let _ = should_cancel;
    Ok(())
}
