use super::*;
pub(crate) fn execute_materialization_request(
    options: &MaterializeOptions,
    request: NativeSyntaxMaterializationRequest,
) -> Outcome {
    let identity = capture_materialization_identity(options)?;
    validate_native_request_identity(identity.as_ref(), &request.source_root)?;
    validate_configured_storage_root(options, identity.as_ref())?;

    let owner = identity
        .as_ref()
        .ok_or("syntax write requires a bound repository")?;
    let response = super::super::migration::run(options, owner, &request)?;
    Ok((request, response))
}
