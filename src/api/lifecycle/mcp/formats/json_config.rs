mod destination;
use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use serde_json::json;
use std::collections::BTreeMap;

pub(super) fn render_json_http_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<RenderedNativeConfig, String> {
    let mut payload = existing
        .filter(|text| !text.trim().is_empty())
        .map(serde_json::from_str::<serde_json::Value>)
        .transpose()
        .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
        .unwrap_or_else(|| json!({}));
    if !payload.is_object() {
        return Err("MCP config must contain a JSON object".to_string());
    }
    let entry = http_json_entry(adapter, url, headers);
    let root_path = json_adapter_root_path(adapter);
    let previous = json_container_mut(&mut payload, &root_path)?
        .get(&descriptor.name)
        .cloned();
    if previous.as_ref() == Some(&entry) {
        return Ok(RenderedNativeConfig {
            text: existing.unwrap_or_default().to_string(),
            action: "unchanged".to_string(),
            entry,
            patch: json!({}),
            payload,
            legacy_cleanup: json!({"action": "unchanged", "requested": []}),
        });
    }
    if let Some(previous) = previous.as_ref() {
        let recognized_stdio = parse_json_stdio_entry(previous)
            .ok()
            .is_some_and(|candidate| candidate == descriptor_signature(descriptor));
        if !recognized_stdio {
            return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
        }
    }
    json_container_mut(&mut payload, &root_path)?.insert(descriptor.name.clone(), entry.clone());
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    Ok(RenderedNativeConfig {
        action: if previous.is_none() {
            "created"
        } else {
            "updated"
        }
        .to_string(),
        text,
        entry: entry.clone(),
        patch: json!({"path": root_path, "server_name": descriptor.name, "entry": entry}),
        payload,
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}

fn http_json_entry(
    adapter: &str,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> serde_json::Value {
    let mut entry = serde_json::Map::new();
    match adapter {
        "lmstudio" => {}
        "openclaw" => {
            entry.insert("transport".to_string(), json!("streamable-http"));
        }
        _ => {
            entry.insert("type".to_string(), json!("http"));
        }
    }
    entry.insert("url".to_string(), json!(url));
    if !headers.is_empty() {
        entry.insert("headers".to_string(), json!(headers));
    }
    serde_json::Value::Object(entry)
}

pub(super) fn render_json_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let mut payload = existing
        .filter(|text| !text.trim().is_empty())
        .map(serde_json::from_str::<serde_json::Value>)
        .transpose()
        .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
        .unwrap_or_else(|| json!({}));
    if !payload.is_object() {
        return Err("MCP config must contain a JSON object".to_string());
    }
    let root_path = match adapter {
        "github-copilot" => vec!["servers"],
        "openclaw" => vec!["mcp", "servers"],
        _ => vec!["mcpServers"],
    };
    let include_type = !matches!(adapter, "claude" | "generic");
    let entry = descriptor.stdio_entry(include_type, false);
    let previous = json_container_mut(&mut payload, &root_path)?
        .get(&descriptor.name)
        .cloned();
    let matching_managed_entry = previous
        .as_ref()
        .and_then(|value| json_stdio_matches(value, descriptor).ok())
        .unwrap_or(false);
    if matches!(
        existing_entry_policy,
        McpExistingEntryPolicy::RejectDifferent
    ) && previous.is_some()
        && !matching_managed_entry
    {
        if let Some(previous) = previous.as_ref() {
            json_stdio_matches(previous, descriptor)?;
        }
        return Err(format!(
            "refusing to overwrite existing MCP server {} with a different command or args",
            descriptor.name
        ));
    }
    if !matching_managed_entry {
        json_container_mut(&mut payload, &root_path)?
            .insert(descriptor.name.clone(), entry.clone());
    }
    let action = if matching_managed_entry {
        "unchanged".to_string()
    } else {
        action_for_json(previous.as_ref(), &entry, existing.is_some())
    };
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    let action = if existing == Some(text.as_str()) {
        "unchanged".to_string()
    } else {
        action
    };
    Ok(RenderedNativeConfig {
        text,
        action,
        entry,
        patch: payload.clone(),
        payload,
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}

pub(super) fn json_adapter_root_path(adapter: &str) -> Vec<&'static str> {
    match adapter {
        "github-copilot" => vec!["servers"],
        "openclaw" => vec!["mcp", "servers"],
        _ => vec!["mcpServers"],
    }
}

mod container;
mod entry;
mod lookup;
mod object;
mod remove;
mod rename;
pub(super) use container::*;
use entry::json_stdio_matches;
pub(super) use entry::parse_json_stdio_entry;
pub(super) use lookup::*;
pub(super) use remove::*;
pub(super) use rename::*;
fn action_for_json(
    previous: Option<&serde_json::Value>,
    next_value: &serde_json::Value,
    file_exists: bool,
) -> String {
    if !file_exists {
        "created".to_string()
    } else if previous == Some(next_value) {
        "unchanged".to_string()
    } else {
        "updated".to_string()
    }
}

#[cfg(test)]
#[test]
fn json_loader_preserves_unknown_fields() {
    assert_eq!(object::load(Some("  ")).unwrap(), json!({}));
    assert_eq!(
        object::load(Some(r#"{"extra":1}"#)).unwrap(),
        json!({"extra":1})
    );
    assert!(object::load(Some("[]")).is_err());
}
