use crate::api::lifecycle::mcp::formats::codex::{
    find_toml_block, parse_toml_http_url, parse_toml_stdio_entry, remove_codex_config,
    remove_toml_block, rename_codex_registration, render_codex_config, render_codex_http_config,
    upsert_toml_block,
};
use crate::api::lifecycle::mcp::formats::hermes::{
    hermes_yaml_block_from_endpoint_entries, remove_hermes_config, rename_hermes_registration,
    render_hermes_config, render_hermes_http_config, ManagedHermesEndpoint,
};
use crate::api::lifecycle::mcp::formats::hermes_syntax::{
    parse_hermes_endpoint_entries, parse_hermes_managed_entries, remove_marked_block,
    upsert_marked_block,
};
use crate::api::lifecycle::mcp::formats::json_config::{
    json_adapter_root_path, json_container, json_container_mut, parse_json_stdio_entry,
    remove_json_config, rename_json_registration, render_json_config, render_json_http_config,
};
use crate::api::lifecycle::mcp::formats::model::{
    ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig, RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{
    McpEndpointDescriptor, McpExistingEntryPolicy, McpServerDescriptor, McpServerRegistration,
};
use serde_json::json;

pub(in crate::api::lifecycle) mod codex;
pub(in crate::api::lifecycle) mod hermes;
pub(in crate::api::lifecycle) mod hermes_syntax;
pub(in crate::api::lifecycle) mod json_config;
pub(in crate::api::lifecycle) mod model;

mod command;
mod inspect;
mod lookup;
mod urls;
use command::inspect_client_registration;
pub(super) use inspect::inspect_client_endpoint_registration;
mod json_move;
mod move_http;
mod rename;
mod toml_move;
mod yaml_move;
use move_http::rename_http_client_registration;
pub(super) use rename::rename_client_registration;
mod cleanup;
mod http;
mod legacy;
mod remove;
mod stdio;
pub(in crate::api::lifecycle) use http::render_client_http_config;
use legacy::apply_legacy_cleanup;
pub(super) use remove::remove_client_config;
pub(super) use stdio::render_client_config;
#[cfg(test)]
#[test]
fn http_inspection_finds_nested_servers() {
    let data = r#"{"mcp":{"servers":{"test":{"url":"endpoint"}}}}"#;
    assert_eq!(
        lookup::url("openclaw", data, "test").unwrap().as_deref(),
        Some("endpoint")
    );
}

#[cfg(test)]
#[test]
fn http_rename_keeps_destination_on_conflict() {
    let data = r#"{"servers":{"a":{"url":"one"},"b":{"url":"two"}}}"#;
    assert!(
        matches!(json_move::rename("github-copilot",data,"a","b"),Err(message) if message.contains("different endpoint"))
    );
}

#[cfg(test)]
#[test]
fn legacy_cleanup_skips_active_name() {
    let data = r#"{"servers":{"a":{}}}"#;
    let report =
        legacy::apply_legacy_cleanup("github-copilot", data, "a", &["a".to_string()]).unwrap();
    assert_eq!(report["text"], data);
}
