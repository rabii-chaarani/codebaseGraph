use super::*;
pub(super) fn validate(request: &QueryRequest) -> Result<(), ApiError> {
    if request.statement.is_empty() {
        return Err(ApiError::new(
            "missing_query",
            "graph_query requires a non-empty statement",
        ));
    }
    if request.limit == 0 || request.limit > 1000 {
        return Err(ApiError::new(
            "invalid_limit",
            "graph_query limit must be between 1 and 1000",
        ));
    }
    if !request.parameters.is_object() {
        return Err(ApiError::new(
            "query_invalid_parameters",
            "query parameters must be an object",
        ));
    }
    Ok(())
}
