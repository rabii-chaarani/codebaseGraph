use super::*;
use crate::api::{OutputFormat, RepoSelector, RepositoryLifecycleRequest};
pub(super) fn build(options: &UninstallOptions) -> RepositoryLifecycleRequest {
    RepositoryLifecycleRequest {
        repo: RepoSelector {
            repo_root: options.repo_root.clone(),
            config_path: options.config.clone(),
            db_path: None,
            manifest_path: None,
        },
        action: "uninstall".to_string(),
        output_format: if options.json {
            OutputFormat::Typed
        } else {
            OutputFormat::Block
        },
        dry_run: options.dry_run,
        mcp_client: Some(options.mcp_client.clone()),
        agent_hooks: "auto".to_string(),
        mcp_config_path: options.client_config_path.clone(),
        instructions_target: None,
        skip_mcp_config: false,
        mcp_transport: crate::api::McpTransport::Auto,
        mcp_daemon_port: None,
        mode: "changed".to_string(),
        include_fts: true,
    }
}
