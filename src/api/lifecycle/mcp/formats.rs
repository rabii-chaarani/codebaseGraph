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

pub(super) fn inspect_client_endpoint_registration(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<McpServerRegistration>, String> {
    let http_url = match adapter {
        "codex" => {
            find_toml_block(existing, server_name).and_then(|block| parse_toml_http_url(&block))
        }
        "hermes" => parse_hermes_endpoint_entries(existing)?
            .0
            .get(server_name)
            .and_then(|entry| match entry {
                ManagedHermesEndpoint::Http { url } => Some(url.clone()),
                ManagedHermesEndpoint::Stdio(_) => None,
            }),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            let payload = if existing.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(existing)
                    .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
            };
            json_container(&payload, &json_adapter_root_path(adapter))?
                .and_then(|container| container.get(server_name))
                .and_then(|entry| entry.get("url"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        }
        other => return Err(format!("Unsupported MCP client adapter: {other}")),
    };
    if let Some(url) = http_url {
        return Ok(Some(McpServerRegistration {
            command: String::new(),
            args: Vec::new(),
            url: Some(url),
            transport: "streamable_http".to_string(),
        }));
    }
    inspect_client_registration(adapter, existing, server_name).map(|entry| {
        entry.map(|entry| McpServerRegistration {
            command: entry.command,
            args: entry.args,
            url: None,
            transport: "stdio".to_string(),
        })
    })
}

fn inspect_client_registration(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<ManagedStdioEntry>, String> {
    match adapter {
        "codex" => find_toml_block(existing, server_name)
            .map(|block| parse_toml_stdio_entry(&block))
            .transpose(),
        "hermes" => parse_hermes_managed_entries(existing)
            .map(|(entries, _)| entries.get(server_name).cloned()),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            let payload = if existing.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str::<serde_json::Value>(existing)
                    .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
            };
            let root_path = json_adapter_root_path(adapter);
            let Some(container) = json_container(&payload, &root_path)? else {
                return Ok(None);
            };
            container
                .get(server_name)
                .map(parse_json_stdio_entry)
                .transpose()
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}

pub(super) fn rename_client_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    if inspect_client_endpoint_registration(adapter, existing, source_name)?
        .as_ref()
        .is_some_and(|entry| entry.transport == "streamable_http")
    {
        return rename_http_client_registration(adapter, existing, source_name, destination_name);
    }
    match adapter {
        "codex" => rename_codex_registration(existing, source_name, destination_name),
        "hermes" => rename_hermes_registration(existing, source_name, destination_name),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            rename_json_registration(adapter, existing, source_name, destination_name)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}

fn rename_http_client_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    match adapter {
        "codex" => {
            let source = find_toml_block(existing, source_name)
                .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
            let source_url = parse_toml_http_url(&source)
                .ok_or_else(|| format!("MCP server {source_name} is not an HTTP entry"))?;
            if let Some(destination) = find_toml_block(existing, destination_name) {
                if parse_toml_http_url(&destination).as_deref() != Some(source_url.as_str()) {
                    return Err(format!(
                        "refusing to rename MCP server {source_name}: destination {destination_name} has a different endpoint"
                    ));
                }
                return Ok(RenamedNativeConfig {
                    text: remove_toml_block(existing, source_name).0,
                    action: "deduplicated".to_string(),
                    registration: None,
                });
            }
            let renamed = source.replace(
                &format!("[mcp_servers.{source_name}]"),
                &format!("[mcp_servers.{destination_name}]"),
            );
            let without_source = remove_toml_block(existing, source_name).0;
            Ok(RenamedNativeConfig {
                text: upsert_toml_block(&without_source, destination_name, &renamed).0,
                action: "renamed".to_string(),
                registration: None,
            })
        }
        "hermes" => {
            let (mut entries, _) = parse_hermes_endpoint_entries(existing)?;
            let source = entries
                .get(source_name)
                .cloned()
                .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
            let action = if let Some(destination) = entries.get(destination_name) {
                if destination != &source {
                    return Err(format!(
                        "refusing to rename MCP server {source_name}: destination {destination_name} has a different endpoint"
                    ));
                }
                "deduplicated"
            } else {
                entries.insert(destination_name.to_string(), source);
                "renamed"
            };
            entries.remove(source_name);
            let patch = hermes_yaml_block_from_endpoint_entries(&entries);
            Ok(RenamedNativeConfig {
                text: if entries.is_empty() {
                    remove_marked_block(existing).0
                } else {
                    upsert_marked_block(existing, &patch).0
                },
                action: action.to_string(),
                registration: None,
            })
        }
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            let mut payload = serde_json::from_str::<serde_json::Value>(existing)
                .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?;
            let container = json_container_mut(&mut payload, &json_adapter_root_path(adapter))?;
            let source = container
                .get(source_name)
                .cloned()
                .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
            let action = if let Some(destination) = container.get(destination_name) {
                if destination != &source {
                    return Err(format!(
                        "refusing to rename MCP server {source_name}: destination {destination_name} has a different endpoint"
                    ));
                }
                "deduplicated"
            } else {
                container.insert(destination_name.to_string(), source);
                "renamed"
            };
            container.remove(source_name);
            Ok(RenamedNativeConfig {
                text: serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?
                    + "\n",
                action: action.to_string(),
                registration: None,
            })
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}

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
