use super::*;
pub(super) fn build(
    bundle: PathBuf,
    out: PathBuf,
    base_url: Option<String>,
) -> Result<TransportPayload, TransportError> {
    let api = api_for_bundle(&bundle)?;
    let response = execute(
        &api,
        WikiOperationRequest::BuildSite(BuildSiteRequest {
            bundle_root: bundle,
            output_root: out,
            base_url: base_url.unwrap_or_default(),
        }),
    )?;
    response_payload("site rendered", response)
}
pub(super) fn inspect(
    bundle: PathBuf,
    concept_id: String,
) -> Result<TransportPayload, TransportError> {
    let (api, bundle_id) = api_and_bundle_id(&bundle)?;
    let response = execute(
        &api,
        WikiOperationRequest::GetConcept(GetConceptRequest {
            bundle_id,
            concept_id,
        }),
    )?;
    response_payload("concept loaded", response)
}
pub(super) fn check_links(bundle: PathBuf) -> Result<TransportPayload, TransportError> {
    let api = api_for_bundle(&bundle)?;
    let response = execute(
        &api,
        WikiOperationRequest::CheckLinks(CheckLinksRequest {
            bundle_root: bundle,
        }),
    )?;
    response_payload("link check complete", response)
}
