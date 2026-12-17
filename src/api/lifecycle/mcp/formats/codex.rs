use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use serde_json::json;
use std::collections::BTreeMap;

pub(super) fn render_codex_http_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<RenderedNativeConfig, String> {
    let mut lines = vec![
        format!("[mcp_servers.{}]", descriptor.name),
        format!(
            "url = {}",
            serde_json::to_string(url).map_err(|error| error.to_string())?
        ),
        format!("startup_timeout_sec = {}", descriptor.timeout),
    ];
    if !headers.is_empty() {
        lines.push(format!(
            "http_headers = {}",
            serde_json::to_string(headers).map_err(|error| error.to_string())?
        ));
    }
    let patch = lines.join("\n") + "\n";
    let entry =
        json!({"url": url, "http_headers": headers, "startup_timeout_sec": descriptor.timeout});
    let existing_text = existing.unwrap_or_default();
    let previous = find_toml_block(existing_text, &descriptor.name);
    if let Some(block) = previous.as_ref() {
        if parse_toml_http_url(block).as_deref() == Some(url) {
            return Ok(RenderedNativeConfig {
                text: existing_text.to_string(),
                action: "unchanged".to_string(),
                entry,
                patch: json!(block),
                payload: json!(existing_text),
                legacy_cleanup: json!({"action": "unchanged", "requested": []}),
            });
        }
        let recognized_stdio = parse_toml_stdio_entry(block)
            .ok()
            .is_some_and(|entry| entry == descriptor_signature(descriptor));
        if !recognized_stdio {
            return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
        }
    }
    let (text, previous) = upsert_toml_block(existing_text, &descriptor.name, &patch);
    Ok(RenderedNativeConfig {
        action: if previous.is_none() {
            "created"
        } else {
            "updated"
        }
        .to_string(),
        text,
        entry,
        patch: json!(patch),
        payload: json!(patch),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}

pub(super) fn parse_toml_http_url(block: &str) -> Option<String> {
    block.lines().find_map(|line| {
        line.trim()
            .strip_prefix("url = ")
            .and_then(|value| serde_json::from_str::<String>(value).ok())
    })
}

pub(super) fn render_codex_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let entry = descriptor.stdio_entry(false, true);
    let patch = codex_toml_block(descriptor);
    if let Some(previous) = find_toml_block(existing.unwrap_or_default(), &descriptor.name) {
        match toml_stdio_matches(&previous, descriptor) {
            Ok(true) => {
                return Ok(RenderedNativeConfig {
                    text: existing.unwrap_or_default().to_string(),
                    action: "unchanged".to_string(),
                    entry,
                    patch: json!(previous),
                    payload: json!(existing.unwrap_or_default()),
                    legacy_cleanup: json!({"action": "unchanged", "requested": []}),
                });
            }
            Ok(false)
                if matches!(
                    existing_entry_policy,
                    McpExistingEntryPolicy::RejectDifferent
                ) =>
            {
                return Err(format!(
                    "refusing to overwrite existing MCP server {} with a different command or args",
                    descriptor.name
                ));
            }
            Err(error)
                if matches!(
                    existing_entry_policy,
                    McpExistingEntryPolicy::RejectDifferent
                ) =>
            {
                return Err(error);
            }
            Ok(false) | Err(_) => {}
        }
    }
    let (text, previous) =
        upsert_toml_block(existing.unwrap_or_default(), &descriptor.name, &patch);
    let action = if existing == Some(text.as_str()) {
        "unchanged".to_string()
    } else if previous.is_none() {
        "created".to_string()
    } else if previous.as_deref() == Some(patch.trim_end()) {
        "unchanged".to_string()
    } else {
        "updated".to_string()
    };
    Ok(RenderedNativeConfig {
        text,
        action,
        entry,
        patch: json!(patch),
        payload: json!(patch),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}

mod remove;
mod rename;
pub(super) use remove::*;
pub(super) use rename::*;
mod edit;
mod encode;
mod entry;
mod section;
pub(super) use edit::*;
pub(in crate::api::lifecycle) use encode::codex_toml_block;
pub(in crate::api::lifecycle) use entry::parse_toml_stdio_entry;
use entry::toml_stdio_matches;

#[cfg(test)]
#[test]
fn sections_include_environment() {
    let lines = ["[mcp_servers.a]", "[mcp_servers.a.env]", "[mcp_servers.b]"];
    assert_eq!(section::bounds(&lines, "a"), Some((0, 2)));
}

#[cfg(test)]
#[test]
fn rename_updates_both_headers() {
    assert_eq!(
        rename::headers("[mcp_servers.a]\n[mcp_servers.a.env]", "a", "b"),
        "[mcp_servers.b]\n[mcp_servers.b.env]"
    );
}
