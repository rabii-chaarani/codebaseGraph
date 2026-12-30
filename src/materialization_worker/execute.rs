use super::*;
pub(crate) fn execute_worker_file(request_path: &Path, result_path: &Path) -> Result<(), String> {
    let request = request::read(request_path)?;
    process_lifecycle::validate_inherited_containment()?;
    let build_id = request.build_id.clone();
    status(&build_id, "started", 0)?;
    #[cfg(debug_assertions)]
    phase_fixture(request_path)?;
    let outcome = materialize::process(request)?;
    request::write(result_path, &build_id, outcome)?;
    status(&build_id, "completed", 1)
}
fn status(build_id: &str, phase: &str, current: usize) -> Result<(), String> {
    emit_progress(&WorkerProgressFrame {
        version: WORKER_PROTOCOL_VERSION,
        build_id: build_id.to_string(),
        phase: phase.to_string(),
        current,
        total: 1,
        path: None,
    })
}

// Exercise descendant cancellation and accounting inside the real worker group.
#[cfg(debug_assertions)]
fn phase_fixture(request: &Path) -> Result<(), String> {
    use std::process::Stdio;
    let Some(exe) = std::env::var_os("CODEBASE_GRAPH_TEST_PHASE_EXE") else {
        return Ok(());
    };
    let exe = Path::new(&exe).canonicalize().map_err(|e| e.to_string())?;
    let worker = std::env::current_exe().map_err(|e| e.to_string())?;
    check_fixture(&worker, &exe)?;
    let mut command = phase_command(&exe)?;
    command
        .args(["--exact", "test_phase_barrier", "--nocapture"])
        .env("CODEBASE_GRAPH_TEST_PHASE_REQUEST", request)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    process_lifecycle::configure_inherited_command(&mut command)?;
    if !command.status().map_err(|e| e.to_string())?.success() {
        return Err("lifecycle fixture failed".into());
    }
    Ok(())
}

#[cfg(debug_assertions)]
fn phase_command(exe: &Path) -> Result<std::process::Command, String> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    let command = if let Some(dir) = std::env::var_os("CODEBASE_GRAPH_PHASE_TIMING_DIR") {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut timer = Command::new("/usr/bin/time");
        timer
            .arg("-o")
            .arg(Path::new(&dir).join("phase.time"))
            .arg(exe);
        timer
    } else {
        Command::new(exe)
    };
    #[cfg(not(target_os = "macos"))]
    let command = Command::new(exe);
    Ok(command)
}

#[cfg(debug_assertions)]
fn check_fixture(worker: &Path, exe: &Path) -> Result<(), String> {
    let worker = worker.canonicalize().map_err(|e| e.to_string())?;
    let deps = worker.parent().ok_or("worker directory")?.join("deps");
    if exe.parent() != Some(deps.as_path())
        || !exe.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
            n.starts_with("refresh_recovery_process-") || n.starts_with("storage_maintenance-")
        })
    {
        return Err("unexpected lifecycle fixture".into());
    }
    Ok(())
}

#[cfg(all(test, debug_assertions))]
#[test]
fn fixture_requires_actual_worker_sibling_and_allowed_name() {
    let root = crate::test_paths::unique_temp_dir("phase-path");
    let deps = root.join("deps");
    fs::create_dir_all(&deps).unwrap();
    let worker = root.join("worker.exe");
    fs::write(&worker, b"").unwrap();
    let alias = deps.join("..").join("worker.exe");
    let name = "refresh_recovery_process-123.exe";
    let fixture = deps.join(name);
    fs::write(&fixture, b"").unwrap();
    let fixture = fixture.canonicalize().unwrap();
    assert!(check_fixture(&alias, &fixture).is_ok());
    assert!(check_fixture(&worker, &root.join(name)).is_err());
    assert!(check_fixture(&worker, &fixture.with_file_name("other.exe")).is_err());
    fs::remove_dir_all(root).unwrap();
}
