use super::*;

pub(super) fn read(request_path: &Path) -> Result<MaterializationWorkerRequest, String> {
    let request: MaterializationWorkerRequest = serde_json::from_reader(BufReader::new(
        File::open(request_path)
            .map_err(|error| format!("failed to open materialization worker request: {error}"))?,
    ))
    .map_err(|error| format!("failed to parse materialization worker request: {error}"))?;
    if request.version != WORKER_PROTOCOL_VERSION {
        return Err(format!(
            "unsupported materialization worker protocol {}; expected {WORKER_PROTOCOL_VERSION}",
            request.version
        ));
    }
    Ok(request)
}
pub(super) fn write(
    result_path: &Path,
    build_id: &str,
    outcome: Result<NativeSyntaxMaterializationResponse, String>,
) -> Result<(), String> {
    process_lifecycle::write_private_json(
        result_path,
        &MaterializationWorkerResult {
            version: WORKER_PROTOCOL_VERSION,
            build_id: build_id.to_string(),
            outcome,
        },
    )
    .map_err(|error| format!("failed to write materialization worker result: {error}"))
}
