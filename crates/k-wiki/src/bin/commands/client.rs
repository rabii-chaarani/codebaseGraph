use super::*;
pub(super) fn api_for_bundle(
    bundle: &Path,
) -> Result<OkfWikiApi<LocalWikiService>, TransportError> {
    Ok(LocalWikiService::new(vec![bundle.to_path_buf()]).into_api())
}

pub(super) fn api_and_bundle_id(
    bundle: &Path,
) -> Result<(OkfWikiApi<LocalWikiService>, String), TransportError> {
    let loaded = load_bundle(bundle)
        .map_err(|_| TransportError::new("bundle_not_found", "bundle could not be loaded"))?;
    Ok((api_for_bundle(bundle)?, loaded.id))
}

pub(super) fn execute(
    api: &OkfWikiApi<LocalWikiService>,
    request: WikiOperationRequest,
) -> Result<WikiOperationResponse, TransportError> {
    api.execute_operation(&request).map_err(transport_error)
}

pub(super) fn response_payload(
    summary: &str,
    response: WikiOperationResponse,
) -> Result<TransportPayload, TransportError> {
    let structured = serde_json::to_value(response).map_err(serialization_error)?;
    Ok(TransportPayload::structured(summary, structured))
}
