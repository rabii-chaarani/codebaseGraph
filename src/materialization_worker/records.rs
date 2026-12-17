use super::*;
pub(super) fn write_worker_request(
    path: &Path,
    request: &MaterializationWorkerRequest,
) -> Result<(), String> {
    process_lifecycle::write_private_json_new(path, request)
        .map_err(|error| format!("failed to write materialization worker request: {error}"))
}

pub(super) fn remove_worker_state(path: &Path, build_id: &str) {
    let owned = File::open(path)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, WorkerState>(BufReader::new(file)).ok())
        .is_some_and(|state| state.build_id == build_id);
    if owned {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn read_worker_result(
    path: &Path,
    build_id: &str,
) -> Result<MaterializationWorkerResult, String> {
    let result: MaterializationWorkerResult =
        serde_json::from_reader(BufReader::new(File::open(path).map_err(|error| {
            format!("failed to open materialization worker result: {error}")
        })?))
        .map_err(|error| format!("failed to parse materialization worker result: {error}"))?;
    if result.version != WORKER_PROTOCOL_VERSION || result.build_id != build_id {
        return Err("materialization worker result identity is invalid".to_string());
    }
    Ok(result)
}
