use super::*;
pub(super) fn run(
    execution: StorageExecution,
    final_request: NativeSyntaxMaterializationRequest,
    identity: Option<&RepositoryIdentity>,
) -> Outcome {
    let started = Instant::now();
    let diagnostics = space::observe(&execution);
    for message in &diagnostics {
        crate::materialization_worker::advisory::report(message);
    }
    let mut response = match crate::db_writer::with_phase_workspace_scope(
        execution.phase_workspace_root(),
        execution.phase_owner_scope(),
        match &execution {
            StorageExecution::Direct { session, .. } => session.candidate_reservation(),
            StorageExecution::Managed { .. } => None,
        },
        || crate::execution::execute_for_publication(&final_request),
    ) {
        Ok(response) => response,
        Err(error) => return Err(execution.abort_with_cleanup(error)),
    };
    response.diagnostics.extend(diagnostics);
    response.phase_timings.insert(
        "native_cli_seconds".to_string(),
        started.elapsed().as_secs_f64(),
    );
    finalize_materialization(execution, &final_request, &mut response, identity)?;
    Ok((final_request, response))
}
