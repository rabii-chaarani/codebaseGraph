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

pub(super) fn remove_json_config(
    adapter: &str,
    existing: Option<&str>,
    server_name: &str,
) -> Result<RemovedNativeConfig, String> {
    let Some(existing) = existing else {
        return Ok(RemovedNativeConfig {
            text: String::new(),
            action: "unchanged".to_string(),
            previous: serde_json::Value::Null,
            payload: json!({}),
        });
    };
    let mut payload = if existing.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str::<serde_json::Value>(existing)
            .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
    };
    if !payload.is_object() {
        return Err("MCP config must contain a JSON object".to_string());
    }
    let root_path = match adapter {
        "github-copilot" => vec!["servers"],
        "openclaw" => vec!["mcp", "servers"],
        _ => vec!["mcpServers"],
    };
    let previous = json_container_mut(&mut payload, &root_path)?.remove(server_name);
    let action = if previous.is_some() {
        "removed"
    } else {
        "unchanged"
    }
    .to_string();
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    Ok(RemovedNativeConfig {
        text,
        action,
        previous: previous.unwrap_or(serde_json::Value::Null),
        payload,
    })
}

pub(super) fn rename_json_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let mut payload = if existing.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str::<serde_json::Value>(existing)
            .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?
    };
    let root_path = json_adapter_root_path(adapter);
    let container = json_container_mut(&mut payload, &root_path)?;
    let Some(source) = container.get(source_name).cloned() else {
        return Ok(RenamedNativeConfig {
            text: existing.to_string(),
            action: "unchanged".to_string(),
            registration: None,
        });
    };
    let registration = parse_json_stdio_entry(&source)?;
    let action = if let Some(destination) = container.get(destination_name) {
        let destination = parse_json_stdio_entry(destination)?;
        if destination != registration {
            return Err(format!(
                "refusing to rename MCP server {source_name}: destination {destination_name} has a different command or args"
            ));
        }
        "deduplicated"
    } else {
        container.insert(destination_name.to_string(), source);
        "renamed"
    };
    container.remove(source_name);
    Ok(RenamedNativeConfig {
        text: serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n",
        action: action.to_string(),
        registration: Some(registration),
    })
}

pub(super) fn json_adapter_root_path(adapter: &str) -> Vec<&'static str> {
    match adapter {
        "github-copilot" => vec!["servers"],
        "openclaw" => vec!["mcp", "servers"],
        _ => vec!["mcpServers"],
    }
}

fn json_stdio_matches(
    previous: &serde_json::Value,
    descriptor: &McpServerDescriptor,
) -> Result<bool, String> {
    Ok(parse_json_stdio_entry(previous)? == descriptor_signature(descriptor))
}

pub(super) fn parse_json_stdio_entry(
    value: &serde_json::Value,
) -> Result<ManagedStdioEntry, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "existing MCP entry must be an object".to_string())?;
    let command = object
        .get("command")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "existing MCP entry must define a string command".to_string())?;
    let args = object
        .get("args")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "existing MCP entry must define a string args array".to_string())?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| "existing MCP entry args must be strings".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ManagedStdioEntry {
        command: command.to_string(),
        args,
    })
}

pub(super) fn json_container_mut<'a>(
    payload: &'a mut serde_json::Value,
    path: &[&str],
) -> Result<&'a mut serde_json::Map<String, serde_json::Value>, String> {
    let mut cursor = payload
        .as_object_mut()
        .ok_or_else(|| "MCP config must contain a JSON object".to_string())?;
    for key in path {
        let next = cursor
            .entry((*key).to_string())
            .or_insert_with(|| json!({}));
        cursor = next
            .as_object_mut()
            .ok_or_else(|| format!("MCP config key must contain an object: {}", path.join(".")))?;
    }
    Ok(cursor)
}

pub(super) fn json_container<'a>(
    payload: &'a serde_json::Value,
    path: &[&str],
) -> Result<Option<&'a serde_json::Map<String, serde_json::Value>>, String> {
    let Some(mut cursor) = payload.as_object() else {
        return Err("MCP config must contain a JSON object".to_string());
    };
    for key in path {
        let Some(next) = cursor.get(*key) else {
            return Ok(None);
        };
        cursor = next
            .as_object()
            .ok_or_else(|| format!("MCP config key must contain an object: {}", path.join(".")))?;
    }
    Ok(Some(cursor))
}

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
