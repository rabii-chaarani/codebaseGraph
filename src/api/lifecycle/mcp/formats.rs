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
pub(super) fn render_client_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
    legacy_server_names: &[String],
) -> Result<RenderedNativeConfig, String> {
    let mut rendered = match adapter {
        "codex" => render_codex_config(existing, descriptor, existing_entry_policy),
        "hermes" => render_hermes_config(existing, descriptor, existing_entry_policy),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            render_json_config(adapter, existing, descriptor, existing_entry_policy)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }?;
    rendered.legacy_cleanup = apply_legacy_cleanup(
        adapter,
        rendered.text.as_str(),
        descriptor.name.as_str(),
        legacy_server_names,
    )?;
    if let Some(cleaned_text) = rendered
        .legacy_cleanup
        .get("text")
        .and_then(serde_json::Value::as_str)
    {
        rendered.text = cleaned_text.to_string();
    }
    if rendered.action == "unchanged"
        && rendered
            .legacy_cleanup
            .get("action")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|value| value != "unchanged")
    {
        rendered.action = "updated".to_string();
    }
    Ok(rendered)
}

pub(in crate::api::lifecycle) fn render_client_http_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    legacy_server_names: &[String],
) -> Result<RenderedNativeConfig, String> {
    let McpEndpointDescriptor::StreamableHttp { url, headers } = endpoint else {
        return Err("HTTP renderer requires a Streamable HTTP endpoint".to_string());
    };
    let mut rendered = match adapter {
        "codex" => render_codex_http_config(existing, descriptor, url, headers),
        "hermes" => render_hermes_http_config(existing, descriptor, url),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            render_json_http_config(adapter, existing, descriptor, url, headers)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }?;
    rendered.legacy_cleanup = apply_legacy_cleanup(
        adapter,
        rendered.text.as_str(),
        descriptor.name.as_str(),
        legacy_server_names,
    )?;
    if let Some(cleaned_text) = rendered
        .legacy_cleanup
        .get("text")
        .and_then(serde_json::Value::as_str)
    {
        rendered.text = cleaned_text.to_string();
    }
    if rendered.action == "unchanged"
        && rendered
            .legacy_cleanup
            .get("action")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|action| action != "unchanged")
    {
        rendered.action = "updated".to_string();
    }
    Ok(rendered)
}

pub(super) fn remove_client_config(
    adapter: &str,
    existing: Option<&str>,
    server_name: &str,
) -> Result<RemovedNativeConfig, String> {
    match adapter {
        "codex" => remove_codex_config(existing, server_name),
        "hermes" => remove_hermes_config(existing, server_name),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            remove_json_config(adapter, existing, server_name)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}

fn apply_legacy_cleanup(
    adapter: &str,
    text: &str,
    server_name: &str,
    legacy_server_names: &[String],
) -> Result<serde_json::Value, String> {
    let mut current = text.to_string();
    let mut removed = Vec::new();
    for legacy_name in legacy_server_names {
        if legacy_name == server_name {
            continue;
        }
        let removed_config = remove_client_config(adapter, Some(&current), legacy_name)?;
        if removed_config.action == "removed" {
            removed.push(legacy_name.clone());
            current = removed_config.text;
        }
    }
    Ok(json!({
        "action": if removed.is_empty() { "unchanged" } else { "removed" },
        "requested": legacy_server_names,
        "removed": removed,
        "text": current,
    }))
}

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
