use super::*;
pub(super) fn receive(
    stream: &mut TcpStream,
    accepted_at: Instant,
    state: &CoordinatorState,
) -> Result<CoordinatorRequest, CoordinatorReply> {
    let request: CoordinatorRequest =
        read_frame_until(stream, accepted_at + COORDINATOR_FRAME_TIMEOUT)
            .map_err(coordinator_request_receive_failure)?;
    if request.version != COORDINATOR_PROTOCOL_VERSION || request.token != state.token {
        return Err(CoordinatorReply::Failure(ApiError::new(
            COORDINATOR_AUTHENTICATION_FAILED,
            "repository coordinator protocol or token is invalid",
        )));
    }
    Ok(request)
}
pub(super) fn prepare(
    request: CoordinatorRequest,
    accepted_at: Instant,
    prepare: &Prepare,
) -> Result<Prepared, CoordinatorReply> {
    let CoordinatorCommand::Execute {
        operation_id,
        invocation,
    } = request.command
    else {
        return Err(CoordinatorReply::Pong);
    };
    let context = admission::budget(
        &operation_id,
        request.timeout_ms,
        request.read_budget_ms,
        accepted_at,
    )
    .map_err(CoordinatorReply::Failure)?;
    let (invocation, legacy_confirmation) =
        prepare(&operation_id, invocation).map_err(CoordinatorReply::Failure)?;
    context.remaining().map_err(CoordinatorReply::Failure)?;
    Ok(Prepared {
        operation_id,
        invocation,
        context,
        legacy_confirmation,
    })
}
pub(super) struct Prepared {
    pub(super) operation_id: String,
    pub(super) invocation: OperationInvocation,
    pub(super) context: ExecutionContext,
    pub(super) legacy_confirmation: Option<bool>,
}
