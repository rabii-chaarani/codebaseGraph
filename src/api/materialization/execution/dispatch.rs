use super::*;
pub(crate) fn execute_materialization_request(
    options: &MaterializeOptions,
    request: NativeSyntaxMaterializationRequest,
) -> Outcome {
    let identity = capture_materialization_identity(options)?;
    validate_native_request_identity(identity.as_ref(), &request.source_root)?;
    validate_configured_storage_root(options, identity.as_ref())?;

    if crate::api::syntax_v6() {
        let owner = identity
            .as_ref()
            .ok_or("syntax write requires a bound repository")?;
        let response = super::super::migration::run(options, owner, &request)?;
        return Ok((request, response));
    }
    legacy(options, request, identity)
}
fn legacy(
    options: &MaterializeOptions,
    mut request: NativeSyntaxMaterializationRequest,
    identity: Option<crate::api::context::RepositoryIdentity>,
) -> Outcome {
    let execution = bind::request(options, &mut request, identity.as_ref())?;
    if options.intent == MaterializationIntent::Refresh {
        // Events are hints. A missed edit must still prevent a no-op.
        request.candidate_paths.clear();
        let mut response = match crate::plan_materialization(&request) {
            Ok(response) => response,
            Err(error) => return Err(execution.abort_with_cleanup(error.to_string())),
        };
        if refresh::refresh_plan_is_current(&response) {
            acknowledge_refresh_noop(execution, identity.as_ref(), &mut response)?;
            return Ok((request, response));
        }
    }
    pipeline::run(execution, request, identity.as_ref())
}
