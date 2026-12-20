use super::*;
pub(crate) fn refresh_repository(
    request: &RefreshRequest,
    runtime: &RepoRuntime,
) -> Result<serde_json::Value, ApiError> {
    let options = options(request, runtime);
    let (_request, response) =
        execute_candidate_materialization(&options, options.candidate_paths.clone()).map_err(
            |error| {
                let retryable = is_retryable_refresh_failure(&error);
                ApiError::new("refresh_failed", error).retryable(retryable)
            },
        )?;
    Ok(serde_json::to_value(response).unwrap_or_else(|_| serde_json::json!({})))
}
fn options(request: &RefreshRequest, runtime: &RepoRuntime) -> MaterializeOptions {
    MaterializeOptions {
        mode: request.mode.clone(),
        include_fts: request.include_fts,
        candidate_paths: request.paths.clone(),
        parallel: request.parallel,
        progress: request.progress,
        ..MaterializeOptions::for_runtime(runtime)
    }
}
