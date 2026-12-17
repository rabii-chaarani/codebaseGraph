use crate::api::lifecycle::mcp::formats::hermes_syntax::{
    parse_hermes_endpoint_entries, parse_hermes_managed_entries, remove_marked_block,
    upsert_marked_block,
};
use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ManagedHermesEndpoint {
    Stdio(ManagedStdioEntry),
    Http { url: String },
}

pub(super) fn render_hermes_http_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
) -> Result<RenderedNativeConfig, String> {
    let existing_text = existing.unwrap_or_default();
    let (mut entries, previous) = parse_hermes_endpoint_entries(existing_text)?;
    if entries.get(&descriptor.name)
        == Some(&ManagedHermesEndpoint::Http {
            url: url.to_string(),
        })
    {
        return Ok(RenderedNativeConfig {
            text: existing_text.to_string(),
            action: "unchanged".to_string(),
            entry: json!({"url": url}),
            patch: json!(previous.unwrap_or_default()),
            payload: json!(existing_text),
            legacy_cleanup: json!({"action": "unchanged", "requested": []}),
        });
    }
    if let Some(previous) = entries.get(&descriptor.name) {
        let recognized = matches!(
            previous,
            ManagedHermesEndpoint::Stdio(entry) if entry == &descriptor_signature(descriptor)
        );
        if !recognized {
            return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
        }
    }
    let existed = entries.contains_key(&descriptor.name);
    entries.insert(
        descriptor.name.clone(),
        ManagedHermesEndpoint::Http {
            url: url.to_string(),
        },
    );
    let patch = hermes_yaml_block_from_endpoint_entries(&entries);
    let (text, _) = upsert_marked_block(existing_text, &patch);
    Ok(RenderedNativeConfig {
        text,
        action: if existed { "updated" } else { "created" }.to_string(),
        entry: json!({"url": url}),
        patch: json!(patch),
        payload: json!(patch),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}

pub(super) fn hermes_yaml_block_from_endpoint_entries(
    entries: &BTreeMap<String, ManagedHermesEndpoint>,
) -> String {
    let mut lines = vec![
        "# codebaseGraph MCP servers start".to_string(),
        "mcp_servers:".to_string(),
    ];
    for (name, endpoint) in entries {
        lines.push(format!("  {name}:"));
        match endpoint {
            ManagedHermesEndpoint::Http { url } => {
                lines.push(format!("    url: {}", yaml_scalar(url)));
            }
            ManagedHermesEndpoint::Stdio(entry) => {
                lines.push("    type: stdio".to_string());
                lines.push(format!("    command: {}", yaml_scalar(&entry.command)));
                lines.push("    args:".to_string());
                for arg in &entry.args {
                    lines.push(format!("      - {}", yaml_scalar(arg)));
                }
            }
        }
    }
    lines.push("# codebaseGraph MCP servers end".to_string());
    lines.join("\n") + "\n"
}

pub(super) fn render_hermes_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let entry = descriptor.stdio_entry(true, false);
    let (mut managed, previous) = parse_hermes_managed_entries(existing.unwrap_or_default())?;
    let matching_managed_entry = managed
        .get(&descriptor.name)
        .is_some_and(|value| value == &descriptor_signature(descriptor));
    if matches!(
        existing_entry_policy,
        McpExistingEntryPolicy::RejectDifferent
    ) {
        if let Some(previous) = managed.get(&descriptor.name) {
            if previous != &descriptor_signature(descriptor) {
                return Err(format!(
                    "refusing to overwrite existing MCP server {} with a different command or args",
                    descriptor.name
                ));
            }
        }
    }
    let already_uses_multi_server_block = previous
        .as_deref()
        .is_some_and(|block| block.contains("# codebaseGraph MCP servers start"));
    if matching_managed_entry && already_uses_multi_server_block {
        return Ok(RenderedNativeConfig {
            text: existing.unwrap_or_default().to_string(),
            action: "unchanged".to_string(),
            entry,
            patch: json!(previous.unwrap_or_default()),
            payload: json!(existing.unwrap_or_default()),
            legacy_cleanup: json!({"action": "unchanged", "requested": []}),
        });
    }
    managed.insert(descriptor.name.clone(), descriptor_signature(descriptor));
    let patch = hermes_yaml_block_from_entries(&managed);
    let (text, _) = upsert_marked_block(existing.unwrap_or_default(), &patch);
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

mod edit;
mod remove;
mod rename;
pub(super) use remove::*;
pub(super) use rename::*;
pub(in crate::api::lifecycle) fn hermes_yaml_block_from_entries(
    entries: &BTreeMap<String, ManagedStdioEntry>,
) -> String {
    let mut lines = vec![
        "# codebaseGraph MCP servers start".to_string(),
        "mcp_servers:".to_string(),
    ];
    for (name, entry) in entries {
        lines.push(format!("  {name}:"));
        lines.push("    type: stdio".to_string());
        lines.push(format!("    command: {}", yaml_scalar(&entry.command)));
        lines.push("    args:".to_string());
        for arg in &entry.args {
            lines.push(format!("      - {}", yaml_scalar(arg)));
        }
    }
    lines.push("# codebaseGraph MCP servers end".to_string());
    lines.join("\n") + "\n"
}

pub(in crate::api::lifecycle) fn yaml_scalar(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
#[test]
fn removed_http_entry_preserves_url() {
    assert_eq!(
        edit::previous(Some(ManagedHermesEndpoint::Http {
            url: "example".into()
        })),
        json!({"url":"example"})
    );
}
