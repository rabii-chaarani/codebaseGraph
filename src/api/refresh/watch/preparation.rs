use crate::api::{
    context::RepoRuntime,
    contracts::MaterializationRequest,
    materialization::{MaterializationIntent, MaterializeOptions},
    normalization::normalize_materialize_options,
    refresh::execution::RefreshExecutionPlan,
};

pub(super) fn prepare_watch_execution(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
) -> Result<(RefreshExecutionPlan, MaterializeOptions), String> {
    let mut options = MaterializeOptions::from_request(request, runtime, false);
    normalize_materialize_options(&mut options);
    options.intent = MaterializationIntent::Refresh;
    let execution = RefreshExecutionPlan::new(request.repo.clone(), options.clone())?;
    Ok((execution, options))
}
