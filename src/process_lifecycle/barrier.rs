use super::*;
pub(super) fn before_ready_barrier(
    d: &BuildDescriptorV2,
    owner_gone: &AtomicBool,
) -> Result<(), String> {
    #[cfg(debug_assertions)]
    {
        if let Some(root) = std::env::var_os("CODEBASE_GRAPH_TEST_GUARDIAN_READY_BARRIER_DIR") {
            let root = PathBuf::from(root);
            fs::create_dir_all(&root).map_err(err)?;
            write_private_json(&root.join("before-ready.json"), d)?;
            let deadline = Instant::now() + Duration::from_secs(30);
            while !root.join("CONTINUE").exists() {
                if owner_gone.load(Ordering::Acquire) {
                    return Ok(());
                }
                if Instant::now() >= deadline {
                    return Err("debug guardian READY barrier timed out".into());
                }
                thread::sleep(TICK)
            }
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = (d, owner_gone);
    Ok(())
}
