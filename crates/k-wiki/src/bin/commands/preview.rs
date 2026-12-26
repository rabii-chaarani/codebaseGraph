use super::*;
pub(super) fn serve(
    bundle: PathBuf,
    options: http::HttpServeOptions,
) -> Result<TransportPayload, TransportError> {
    options
        .validate()
        .map_err(|message| TransportError::new("invalid_request", message))?;
    let (api, bundle_id) = api_and_bundle_id(&bundle)?;
    let output_root = preview_output_root(&bundle);
    execute(
        &api,
        WikiOperationRequest::RenderSite(RenderSiteRequest {
            bundle_ids: vec![bundle_id],
            output_root: output_root.clone(),
            base_url: String::new(),
        }),
    )?;

    let address = socket_address(&options)?;
    serve_output(api, output_root, address)
}
pub(super) fn serve_output(
    api: OkfWikiApi<LocalWikiService>,
    output_root: PathBuf,
    address: SocketAddr,
) -> Result<TransportPayload, TransportError> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|_| TransportError::new("invalid_request", "preview runtime could not start"))?;
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(address).await.map_err(|_| {
            TransportError::new("invalid_request", "preview address is unavailable")
        })?;
        eprintln!(
            "Knowledge Wiki preview: http://{}",
            listener.local_addr().unwrap_or(address)
        );
        axum::serve(listener, http::preview_router(api, output_root))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .map_err(|_| {
                TransportError::new("invalid_request", "preview server stopped unexpectedly")
            })
    })?;

    Ok(TransportPayload::text("preview stopped"))
}
