use super::*;
impl CoordinatorClient {
    pub(super) fn send_command_with_recovery(
        &self,
        command: &CoordinatorCommand,
        context: ExecutionContext,
    ) -> Result<CoordinatorReply, ApiError> {
        let deadline = context
            .deadline
            .unwrap_or_else(|| Instant::now() + COMMAND_RETRY_TIMEOUT);
        loop {
            context.remaining()?;
            match self.send_command(command, context) {
                Ok(reply) if reply_is_safe_to_retry(&reply) => {
                    retry::wait(context, deadline, &reply)?;
                }
                Ok(reply) if reply_requires_route_refresh(&reply) => {
                    retry::check_stale(context, deadline, &reply)?;
                    self.refresh_route_with_context(context)?;
                }
                Ok(reply) => return Ok(reply),
                // A transport failure after connect or request transmission is
                // ambiguous: the owner may already be executing the request.
                // Never replay an operation without an explicit pre-dispatch reply.
                Err(error) => return Err(error),
            }
        }
    }
}
