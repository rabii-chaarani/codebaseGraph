use super::*;
mod fields;

pub(super) fn prepare(invocation: &OperationInvocation) -> Result<OperationRequest, ApiError> {
    let args = &invocation.arguments;
    for (key, value) in args.as_object().ok_or_else(|| invalid("arguments"))? {
        if !fields::valid_field(key, value) {
            return Err(invalid(key));
        }
    }
    let mut context = read::context(invocation);
    if context.query.is_some() && context.node_id.is_some() {
        return Err(ApiError::new(
            "invalid_node_reference",
            "Supply a query or a node pair, never both",
        ));
    }
    context.layer = "semantic".into();
    context.profile = "change_impact".into();
    read_defaults::context(&mut context);
    checks::context(&context)?;
    Ok(OperationRequest::Context(context))
}
fn invalid(key: &str) -> ApiError {
    ApiError::new(
        "invalid_argument",
        format!("Invalid change impact argument: {key}"),
    )
}
