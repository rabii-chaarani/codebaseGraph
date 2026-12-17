use super::*;
pub(in crate::api::core) fn execute_query(
    request: &QueryRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    validate_read_only_statement(&request.statement)
        .map_err(|error| ApiError::new("query_validation_failed", error.to_string()))?;
    let output_format = request.output_format;
    let parameters = request
        .parameters
        .as_object()
        .expect("normalized query parameters must be an object")
        .clone();
    let (rows, truncated) = execute_read_only_query(
        &runtime.db_path,
        &request.statement,
        &parameters,
        request.limit,
    )
    .map_err(|error| ApiError::new("query_execution_failed", error.to_string()))?;
    let payload = payload(&request.statement, rows, truncated);
    Ok(OperationResponse::from_payload(
        "query",
        output_format,
        payload,
    ))
}
pub(in crate::api::core) fn payload(
    statement: &str,
    rows: Vec<Vec<serde_json::Value>>,
    truncated: bool,
) -> serde_json::Value {
    serde_json::json!({
        "statement": statement,
        "row_count": rows.len(),
        "rows": rows,
        "truncated": truncated,
    })
}
