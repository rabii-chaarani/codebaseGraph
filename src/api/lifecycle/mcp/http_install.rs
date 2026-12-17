use crate::api::lifecycle::files::{
    read_optional_text, restore_file, snapshot_file, write_text_atomic,
};
use crate::api::lifecycle::mcp::formats::render_client_http_config;
use crate::api::lifecycle::mcp::metadata::manual_legacy_cleanup_payload;
use crate::api::lifecycle::mcp::target::{adapter_id, resolve_mcp_target, supported_mcp_clients};
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpServerDescriptor, McpTargetLocality,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) fn install_mcp_http_endpoint(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let (client, scope) = selection::validate(&options.client, &options.scope)?;
    if client != "all" {
        return install_mcp_http_client_configuration(
            &client, &scope, descriptor, endpoint, options,
        );
    }

    let clients = supported_mcp_clients();
    for candidate in clients {
        let mut preflight = options.clone();
        preflight.client = (*candidate).to_string();
        preflight.dry_run = true;
        install_mcp_http_client_configuration(candidate, &scope, descriptor, endpoint, &preflight)?;
    }
    if options.dry_run {
        return preview::report(&scope, descriptor, endpoint, options);
    }
    all::apply(&scope, descriptor, endpoint, options)
}
mod all;
mod client;
mod endpoint;
mod file;
mod manual;
mod preview;
mod result;
use super::selection;
mod snapshot;
use crate::api::lifecycle::mcp::types::ResolvedMcpTarget;
use client::install_mcp_http_client_configuration;
use endpoint::endpoint_json;

#[cfg(test)]
#[test]
fn desktop_rejects_http_target() {
    let t = ResolvedMcpTarget {
        client: "claude".into(),
        scope: "user".into(),
        locality: McpTargetLocality::Shared,
        path: Some("claude_desktop_config.json".into()),
    };
    assert!(file::path("claude", &t).is_err());
}

#[cfg(test)]
#[test]
fn http_scope_validation_normalizes_client() {
    assert_eq!(
        selection::validate(" ALL ", " Project ").unwrap(),
        ("all".into(), "project".into())
    );
    assert!(selection::validate("codex", "system").is_err());
}
