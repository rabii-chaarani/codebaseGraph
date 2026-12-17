use super::*;
pub(super) fn catalog(
    operation_id: &str,
    invocation: &OperationInvocation,
) -> Result<OperationRequest, ApiError> {
    let arguments = &invocation.arguments;
    let group = match operation_id {
        "schema" | "query-helpers" => None,
        "architecture-queries" => argument_optional_string(arguments, "group"),
        "syntax" => argument_optional_string(arguments, "language"),
        _ => {
            return Err(ApiError::new(
                "unsupported_operation",
                format!("unsupported registered operation input: {operation_id}"),
            ))
        }
    };
    Ok(OperationRequest::Catalog {
        kind: operation_id.to_string(),
        group,
        output_format: invocation.output_format,
    })
}
