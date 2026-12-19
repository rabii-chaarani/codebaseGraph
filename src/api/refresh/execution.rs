mod binding;
mod materialize;

use crate::api::context::RepositoryIdentity;
use crate::api::contracts::RepoSelector;
use crate::api::materialization::execute_candidate_materialization;
use crate::api::materialization::MaterializeOptions;
use crate::protocol::NativeSyntaxMaterializationResponse;

pub(crate) fn execute_refresh_operation(
    options: &MaterializeOptions,
    paths: Vec<String>,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    if let Some(response) = crate::api::idle_refresh(options, &|| false)? {
        return Ok(response);
    }
    let (_request, response) = execute_candidate_materialization(options, paths)?;
    Ok(response)
}

#[derive(Clone, Debug)]
pub(super) struct RefreshExecutionPlan {
    selector: RepoSelector,
    identity: RepositoryIdentity,
    base_options: MaterializeOptions,
}
