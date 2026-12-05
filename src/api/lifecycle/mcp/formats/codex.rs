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

pub(super) fn remove_codex_config(
    existing: Option<&str>,
    server_name: &str,
) -> Result<RemovedNativeConfig, String> {
    let Some(existing) = existing else {
        return Ok(RemovedNativeConfig {
            text: String::new(),
            action: "unchanged".to_string(),
            previous: serde_json::Value::Null,
            payload: json!(""),
        });
    };
    let (text, previous) = remove_toml_block(existing, server_name);
    Ok(RemovedNativeConfig {
        text,
        action: if previous.is_some() {
            "removed".to_string()
        } else {
            "unchanged".to_string()
        },
        previous: previous
            .map(serde_json::Value::String)
            .unwrap_or(serde_json::Value::Null),
        payload: json!(existing),
    })
}

pub(super) fn rename_codex_registration(
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let Some(source_block) = find_toml_block(existing, source_name) else {
        return Ok(RenamedNativeConfig {
            text: existing.to_string(),
            action: "unchanged".to_string(),
            registration: None,
        });
    };
    let registration = parse_toml_stdio_entry(&source_block)?;
    if let Some(destination_block) = find_toml_block(existing, destination_name) {
        if parse_toml_stdio_entry(&destination_block)? != registration {
            return Err(format!(
                "refusing to rename MCP server {source_name}: destination {destination_name} has a different command or args"
            ));
        }
        return Ok(RenamedNativeConfig {
            text: remove_toml_block(existing, source_name).0,
            action: "deduplicated".to_string(),
            registration: Some(registration),
        });
    }
    let renamed_block = source_block
        .replace(
            &format!("[mcp_servers.{source_name}]"),
            &format!("[mcp_servers.{destination_name}]"),
        )
        .replace(
            &format!("[mcp_servers.{source_name}.env]"),
            &format!("[mcp_servers.{destination_name}.env]"),
        );
    let without_source = remove_toml_block(existing, source_name).0;
    let (text, _) = upsert_toml_block(&without_source, destination_name, &renamed_block);
    Ok(RenamedNativeConfig {
        text,
        action: "renamed".to_string(),
        registration: Some(registration),
    })
}

pub(super) fn find_toml_block(existing: &str, server_name: &str) -> Option<String> {
    let lines = existing.lines().collect::<Vec<_>>();
    let header = format!("[mcp_servers.{server_name}]");
    let env_header = format!("[mcp_servers.{server_name}.env]");
    let start = lines
        .iter()
        .position(|line| line.trim() == header || line.trim() == env_header)?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| {
            let trimmed = line.trim();
            trimmed.starts_with('[')
                && trimmed.ends_with(']')
                && trimmed != header
                && trimmed != env_header
        })
        .map(|index| start + 1 + index)
        .unwrap_or(lines.len());
    Some(lines[start..end].join("\n"))
}

fn toml_stdio_matches(block: &str, descriptor: &McpServerDescriptor) -> Result<bool, String> {
    Ok(parse_toml_stdio_entry(block)? == descriptor_signature(descriptor))
}

pub(in crate::api::lifecycle) fn parse_toml_stdio_entry(
    block: &str,
) -> Result<ManagedStdioEntry, String> {
    let mut command = None;
    let mut args = None;
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("command = ") {
            command = Some(
                serde_json::from_str::<String>(value)
                    .map_err(|_| "existing MCP TOML command is not parseable".to_string())?,
            );
        } else if let Some(value) = trimmed.strip_prefix("args = ") {
            args = Some(
                serde_json::from_str::<Vec<String>>(value)
                    .map_err(|_| "existing MCP TOML args are not parseable".to_string())?,
            );
        }
    }
    Ok(ManagedStdioEntry {
        command: command.ok_or_else(|| "existing MCP TOML block is missing command".to_string())?,
        args: args.ok_or_else(|| "existing MCP TOML block is missing args".to_string())?,
    })
}

pub(in crate::api::lifecycle) fn codex_toml_block(descriptor: &McpServerDescriptor) -> String {
    format!(
        "[mcp_servers.{}]\ncommand = {}\nargs = {}\nstartup_timeout_sec = {}\n",
        descriptor.name,
        toml_string(&descriptor.command),
        toml_array(&descriptor.args),
        descriptor.timeout
    )
}

fn toml_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| toml_string(value))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn toml_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(super) fn upsert_toml_block(
    existing: &str,
    server_name: &str,
    block: &str,
) -> (String, Option<String>) {
    let lines = existing.lines().collect::<Vec<_>>();
    let header = format!("[mcp_servers.{server_name}]");
    let env_header = format!("[mcp_servers.{server_name}.env]");
    let start = lines
        .iter()
        .position(|line| line.trim() == header || line.trim() == env_header);
    let Some(start) = start else {
        let prefix = existing.trim_end();
        let separator = if prefix.is_empty() { "" } else { "\n\n" };
        return (format!("{prefix}{separator}{block}"), None);
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| {
            let trimmed = line.trim();
            trimmed.starts_with('[')
                && trimmed.ends_with(']')
                && trimmed != header
                && trimmed != env_header
        })
        .map(|index| start + 1 + index)
        .unwrap_or(lines.len());
    let previous = lines[start..end].join("\n").trim_end().to_string();
    let mut next_lines = Vec::new();
    next_lines.extend(lines[..start].iter().map(|value| (*value).to_string()));
    next_lines.extend(block.trim_end().lines().map(str::to_string));
    next_lines.extend(lines[end..].iter().map(|value| (*value).to_string()));
    (
        next_lines.join("\n").trim_end().to_string() + "\n",
        Some(previous),
    )
}

pub(super) fn remove_toml_block(existing: &str, server_name: &str) -> (String, Option<String>) {
    let lines = existing.lines().collect::<Vec<_>>();
    let header = format!("[mcp_servers.{server_name}]");
    let env_header = format!("[mcp_servers.{server_name}.env]");
    let start = lines
        .iter()
        .position(|line| line.trim() == header || line.trim() == env_header);
    let Some(start) = start else {
        return (existing.to_string(), None);
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| {
            let trimmed = line.trim();
            trimmed.starts_with('[')
                && trimmed.ends_with(']')
                && trimmed != header
                && trimmed != env_header
        })
        .map(|index| start + 1 + index)
        .unwrap_or(lines.len());
    let previous = lines[start..end].join("\n").trim_end().to_string();
    let mut next_lines = Vec::new();
    next_lines.extend(lines[..start].iter().map(|value| (*value).to_string()));
    next_lines.extend(lines[end..].iter().map(|value| (*value).to_string()));
    let text = next_lines.join("\n").trim().to_string();
    let text = if text.is_empty() {
        String::new()
    } else {
        text + "\n"
    };
    (text, Some(previous))
}
