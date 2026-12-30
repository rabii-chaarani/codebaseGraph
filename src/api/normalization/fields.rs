use super::*;
pub(super) fn validate_materialization_fields(mode: &str, operation: &str) -> Result<(), ApiError> {
    if mode != "full" && mode != "changed" {
        return Err(ApiError::new(
            "invalid_materialization_mode",
            format!("{operation} mode must be full or changed"),
        ));
    }
    Ok(())
}
