use super::*;
pub(super) fn validate(
    bundle: PathBuf,
    profile: cli::ValidationProfile,
) -> Result<TransportPayload, TransportError> {
    let api = api_for_bundle(&bundle)?;
    let response = execute(
        &api,
        WikiOperationRequest::ValidateBundle(ValidateBundleRequest {
            bundle_root: bundle,
            profile: validation_profile(profile),
        }),
    )?;
    if let WikiOperationResponse::Validation(result) = response {
        let exit_code = if result.accepted { 0 } else { 1 };
        let text = summary(&result);
        Ok(TransportPayload::structured(
            text,
            serde_json::to_value(WikiOperationResponse::Validation(result))
                .map_err(serialization_error)?,
        )
        .with_exit_code(exit_code))
    } else {
        Err(unexpected_response())
    }
}
