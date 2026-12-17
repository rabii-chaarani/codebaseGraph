use super::*;
use crate::adapters::mcp::options::{McpHttpOptions, McpServeOptions};
use crate::adapters::mcp::refresh::start_configured_api;
pub(super) fn initialize(spec: &McpDaemonSpec) -> Result<McpHttpOptions, String> {
    let serve = McpServeOptions::parse(
        &[
            "--repo-root".to_string(),
            spec.repo_root.to_string_lossy().to_string(),
            "--config".to_string(),
            spec.config_path.to_string_lossy().to_string(),
        ],
        "",
    )
    .map_err(|error| record_daemon_failure_message(spec, "api_options", error))?;
    let mut http = McpHttpOptions {
        serve,
        host: "127.0.0.1".to_string(),
        port: spec.port,
        endpoint_path: "/mcp".to_string(),
        allow_remote: false,
        auth_token: None,
    };
    http.serve.api = Some(
        start_configured_api(&http.serve)
            .map_err(|error| record_daemon_failure_message(spec, "api_initialization", error))?,
    );
    Ok(http)
}
