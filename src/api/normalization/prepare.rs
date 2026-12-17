use super::*;
pub(crate) fn prepare_operation_request(
    operation_id: &str,
    invocation: &OperationInvocation,
) -> Result<OperationRequest, ApiError> {
    let request = match operation_id {
        "health" => health::request(invocation)?,
        "search" => read::search(invocation),
        "context" => read::context(invocation),
        "query" => read::query(invocation),
        _ => lookup::catalog(operation_id, invocation)?,
    };
    Ok(normalize_request(&request))
}
