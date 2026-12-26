use super::*;
use crate::api::catalog::{filter_catalog, load_catalog};
pub(in crate::api::core) fn handle_catalog(
    request: &OperationRequest,
    _runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Catalog { kind, group, .. } = request else {
        return Err(invalid_request("catalog", request));
    };
    let mut payload =
        load_catalog(kind).map_err(|error| ApiError::new("invalid_catalog_kind", error))?;
    filter_catalog(kind, &mut payload, group.as_deref())
        .map_err(|error| ApiError::new("invalid_catalog_group", error))?;
    Ok(OperationResponse::from_payload(
        kind,
        OutputFormat::Typed,
        payload,
    ))
}
