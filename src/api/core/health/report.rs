use super::*;
pub(in crate::api::core) fn execute_health(
    request: &HealthRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;

    let measured = measure(runtime);
    let graph_readable = measured.total.is_ok();
    let refresh_health = refresh_health_payload(
        request.refresh_status.as_ref(),
        graph_readable,
        unix_time_millis(),
    );
    let payload = measured.payload(runtime, refresh_health, request.refresh_status.as_ref());
    Ok(OperationResponse::from_payload(
        "health",
        output_format,
        payload,
    ))
}

pub(in crate::api::core) fn count(path: &Path, exists: bool) -> Result<u64, String> {
    if exists {
        count_graph_nodes(path)
    } else {
        Err(format!("database file does not exist: {}", path.display()))
    }
}
pub(super) struct Measurements {
    pub(super) database_exists: bool,
    pub(super) manifest_exists: bool,
    pub(super) physical_database_bytes: u64,
    pub(super) logical_database_bytes: u64,
    pub(super) total: Result<u64, String>,
}
fn measure(runtime: &RepoRuntime) -> Measurements {
    let database_exists = runtime.db_path.exists();
    let manifest_exists = runtime.manifest_path.exists();
    let physical_database_bytes = physical_database_bytes(runtime);
    let logical_database_bytes = logical_database_bytes(runtime);

    let total = count(&runtime.db_path, database_exists);
    Measurements {
        database_exists,
        manifest_exists,
        physical_database_bytes,
        logical_database_bytes,
        total,
    }
}
