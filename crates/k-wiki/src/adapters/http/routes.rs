use super::{files, handlers, headers::add_security_headers};
use crate::api;
use axum::{http::StatusCode, middleware, routing, Router};
use std::{path::PathBuf, sync::Arc};
pub fn router() -> Router {
    Router::new()
        .route(
            "/healthz",
            routing::get(|| async move { StatusCode::NO_CONTENT }),
        )
        .layer(middleware::map_response(add_security_headers))
}

/// Builds the localhost preview and JSON API router around one public API facade.
///
/// Each API or health request crosses the facade exactly once. Static files are
/// served only from the already-rendered site root and never access source
/// bundle paths.
pub fn preview_router<E>(api: api::OkfWikiApi<E>, site_root: PathBuf) -> Router
where
    E: api::WikiOperationExecutor + Send + Sync + 'static,
{
    let state = PreviewState {
        api: Arc::new(api),
        site_root: Arc::new(site_root),
    };
    Router::new()
        .route("/healthz", routing::get(handlers::api_health::<E>))
        .route("/api", routing::post(handlers::api_operation::<E>))
        .fallback(routing::get(files::serve_static::<E>))
        .layer(middleware::map_response(add_security_headers))
        .with_state(state)
}

pub(super) struct PreviewState<E> {
    pub(super) api: Arc<api::OkfWikiApi<E>>,
    pub(super) site_root: Arc<PathBuf>,
}

impl<E> Clone for PreviewState<E> {
    fn clone(&self) -> Self {
        Self {
            api: Arc::clone(&self.api),
            site_root: Arc::clone(&self.site_root),
        }
    }
}
