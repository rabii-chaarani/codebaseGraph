use super::*;
impl<F> WikiOperationExecutor for F
where
    F: Fn(&WikiOperationRequest) -> Result<WikiOperationResponse, WikiApiError>,
{
    fn execute(
        &self,
        request: &WikiOperationRequest,
    ) -> Result<WikiOperationResponse, WikiApiError> {
        self(request)
    }
}

impl<E> OkfWikiApi<E>
where
    E: WikiOperationExecutor,
{
    pub fn new(executor: E) -> Self {
        Self { executor }
    }

    pub fn execute_operation(
        &self,
        request: &WikiOperationRequest,
    ) -> Result<WikiOperationResponse, WikiApiError> {
        self.executor.execute(request)
    }
}

impl<E> WikiOperationExecutor for OkfWikiApi<E>
where
    E: WikiOperationExecutor,
{
    fn execute(
        &self,
        request: &WikiOperationRequest,
    ) -> Result<WikiOperationResponse, WikiApiError> {
        self.execute_operation(request)
    }
}
