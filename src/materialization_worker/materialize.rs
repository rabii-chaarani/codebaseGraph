use super::*;
pub(super) fn process(
    request: MaterializationWorkerRequest,
) -> Result<Result<NativeSyntaxMaterializationResponse, String>, String> {
    let refresh_result = request.candidate_paths.is_some();
    let mut outcome = match request.candidate_paths {
        Some(candidate_paths) => {
            execute_candidate_materialization(&request.options, candidate_paths)
        }
        None => execute_materialization(&request.options),
    }
    .map(|(_, response)| response);

    if let Ok(response) = &mut outcome {
        for event in &response.progress_events {
            emit_progress_event(&request.build_id, event)?;
        }
        if refresh_result {
            compact_refresh_worker_result(response);
        }
    }
    Ok(outcome)
}
fn compact_refresh_worker_result(response: &mut NativeSyntaxMaterializationResponse) {
    response.snapshots.clear();
    response.rebuilt_entries.clear();
    response.materialized_entries.clear();
    response.copy_statements.clear();
    response.progress_events.clear();
    response
        .diagnostics
        .retain(|line| advisory::is_diagnostic(line));
    response.diff.unchanged.clear();
}
