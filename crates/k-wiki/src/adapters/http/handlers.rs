use super::super::TransportError;
use super::{routes::PreviewState, safe_error_response};
use crate::api;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
pub(super) async fn api_health<E>(State(state): State<PreviewState<E>>) -> Response
where
    E: api::WikiOperationExecutor + Send + Sync + 'static,
{
    execute_api(
        state.api.as_ref(),
        api::WikiOperationRequest::Health(api::HealthRequest::default()),
    )
}

pub(super) async fn api_operation<E>(
    State(state): State<PreviewState<E>>,
    Json(request): Json<api::WikiOperationRequest>,
) -> Response
where
    E: api::WikiOperationExecutor + Send + Sync + 'static,
{
    execute_api(state.api.as_ref(), request)
}

fn execute_api<E>(api: &api::OkfWikiApi<E>, request: api::WikiOperationRequest) -> Response
where
    E: api::WikiOperationExecutor,
{
    match api.execute_operation(&request) {
        Ok(response) => {
            let status = if matches!(&response, api::WikiOperationResponse::Health(health) if !health.ok)
            {
                StatusCode::SERVICE_UNAVAILABLE
            } else {
                StatusCode::OK
            };
            (status, Json(response)).into_response()
        }
        Err(error) => {
            let transport_error = TransportError {
                code: error.code,
                message: error.message,
                details: error.details,
                retryable: error.retryable,
            };
            safe_error_response(&transport_error).into_response()
        }
    }
}
