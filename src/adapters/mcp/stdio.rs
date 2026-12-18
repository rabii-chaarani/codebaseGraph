use super::{handler::GraphServer, refresh::start_configured_api, McpServeOptions};
use rmcp::{service::QuitReason, ServiceExt};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    runtime::Builder,
    sync::Semaphore,
};

pub(crate) fn serve_mcp_stdio(options: McpServeOptions) -> Result<(), String> {
    let server = GraphServer::start(options)?;
    let api = server.options.api.clone();
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    let result = runtime.block_on(async { server.run(rmcp::transport::stdio_pipes()).await });
    if let Some(api) = api {
        api.drain_owned_operation();
    }
    runtime.shutdown_timeout(std::time::Duration::from_secs(2));
    result
}

impl GraphServer {
    fn start(mut options: McpServeOptions) -> Result<Self, String> {
        options.api = Some(start_configured_api(&options)?);
        Ok(Self {
            options,
            slots: Semaphore::new(4).into(),
        })
    }

    async fn run<R, W>(self, transport: (R, W)) -> Result<(), String>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        let service = self
            .serve(transport)
            .await
            .map_err(|error| error.to_string())?;
        match service.waiting().await.map_err(|error| error.to_string())? {
            QuitReason::JoinError(error) => Err(error.to_string()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::exchange;
