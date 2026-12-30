use super::*;
pub(crate) fn execute_worker_file(request_path: &Path, result_path: &Path) -> Result<(), String> {
    let request = request::read(request_path)?;
    process_lifecycle::validate_inherited_containment()?;
    let build_id = request.build_id.clone();
    status(&build_id, "started", 0)?;
    let outcome = advisory::with_build(&build_id, || materialize::process(request))?;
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
