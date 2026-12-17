use super::{mime, paths, routes::PreviewState};
use crate::api::WikiOperationExecutor;
use axum::{
    extract::State,
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
};
use std::fs;
pub(super) async fn serve_static<E>(State(state): State<PreviewState<E>>, uri: Uri) -> Response
where
    E: WikiOperationExecutor + Send + Sync + 'static,
{
    let Some(canonical_target) = paths::resolve(&state.site_root, uri.path()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(bytes) = fs::read(&canonical_target) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let content_type = mime::content_type(&canonical_target);
    axum::http::Response::builder()
        .status(StatusCode::OK)
        .header("content-type", content_type)
        .body(axum::body::Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
