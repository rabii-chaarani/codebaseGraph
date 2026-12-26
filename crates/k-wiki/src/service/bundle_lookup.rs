use super::*;
pub(super) fn find_bundle<'a>(
    projection: &'a WikiProjection,
    id: &str,
) -> Result<&'a crate::model::Bundle, WikiApiError> {
    projection
        .bundles
        .iter()
        .find(|bundle| bundle.id == id)
        .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))
}
