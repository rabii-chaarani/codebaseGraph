use super::*;
pub(super) fn validate(kind: &str, group: Option<&str>) -> Result<(), ApiError> {
    if kind.is_empty() {
        Err(ApiError::new(
            "invalid_catalog_kind",
            "catalog kind must not be empty",
        ))
    } else if kind == "syntax" && group.is_none() {
        Err(ApiError::new(
            "invalid_catalog_group",
            "syntax catalog requires a language",
        ))
    } else {
        Ok(())
    }
}
