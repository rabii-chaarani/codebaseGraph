use crate::api::lifecycle::files::{read_optional_text, write_text_atomic};
use crate::api::lifecycle::mcp::formats::render_client_config;
use crate::api::lifecycle::mcp::http_install::install_mcp_http_endpoint;
use crate::api::lifecycle::mcp::metadata::{
    copilot_studio_metadata, manual_legacy_cleanup_payload,
};
use crate::api::lifecycle::mcp::target::{
    adapter_id, install_scope, resolve_mcp_target, supported_mcp_clients,
};
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor, McpTargetLocality, ResolvedMcpTarget,
};
use serde_json::json;

pub fn install_mcp_server(
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let (client, scope) = super::selection::validate(&options.client, &options.scope)?;
    if client == "all" {
        return Ok(all::install(&scope, descriptor, options));
    }
    install_mcp_client_configuration(&client, &scope, descriptor, options)
}

pub fn install_mcp_endpoint(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    match endpoint {
        McpEndpointDescriptor::Stdio { .. } => install_mcp_server(descriptor, options),
        McpEndpointDescriptor::StreamableHttp { .. } => {
            install_mcp_http_endpoint(descriptor, endpoint, options)
        }
    }
}

mod all;
mod client;
mod discovery;
mod fallback;
mod policy;
mod report;
mod run;
use client::install_mcp_client_configuration;
mod file;
use file::file_adapter_result;
mod command;
pub(in crate::api::lifecycle) use command::native_client_command;
mod diagnostics;
use diagnostics::subprocess_error;

#[cfg(test)]
#[test]
fn claude_command_sets_project_scope() {
    let descriptor = McpServerDescriptor {
        name: "example".into(),
        command: "tool".into(),
        args: vec![],
        repo_root: "repo".into(),
        timeout: 10,
        setup_config_path: None,
        tool_policy: None,
        manual_http_metadata: None,
    };
    let cmd = command::claude("claude-project", "user", &descriptor);
    assert_eq!(cmd[6], "project");
    assert_eq!(cmd.last().unwrap(), "tool");
}

#[cfg(test)]
#[test]
fn legacy_cleanup_disables_native() {
    let mut options = McpClientInstallOptions {
        client: "codex".into(),
        scope: "user".into(),
        client_config_path: None,
        dry_run: true,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::Replace,
        legacy_server_names: vec![],
    };
    assert!(policy::eligible(&options, McpTargetLocality::Shared));
    options.legacy_server_names.push("old".into());
    assert!(!policy::eligible(&options, McpTargetLocality::Shared));
}

#[cfg(test)]
#[test]
fn multi_client_failure_reports_skipped_cleanup() {
    let descriptor = McpServerDescriptor {
        name: "example".into(),
        command: "tool".into(),
        args: vec![],
        repo_root: "repo".into(),
        timeout: 10,
        setup_config_path: None,
        tool_policy: None,
        manual_http_metadata: None,
    };
    let value = all::failure("codex", "local", &descriptor, "failed".into());
    assert_eq!(value["legacy_cleanup"]["action"], "not_run");
}
