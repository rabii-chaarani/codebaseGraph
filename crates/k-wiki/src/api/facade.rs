use super::{WikiApiError, WikiOperationRequest, WikiOperationResponse};

pub trait WikiOperationExecutor {
    fn execute(
        &self,
        request: &WikiOperationRequest,
    ) -> Result<WikiOperationResponse, WikiApiError>;
}

#[derive(Clone, Debug)]
pub struct OkfWikiApi<E> {
    executor: E,
}

mod execution;
#[cfg(test)]
mod tests;
