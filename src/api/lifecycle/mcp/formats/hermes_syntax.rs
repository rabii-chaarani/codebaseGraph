use crate::api::lifecycle::mcp::formats::hermes::ManagedHermesEndpoint;
use crate::api::lifecycle::mcp::formats::model::ManagedStdioEntry;
use std::collections::BTreeMap;

pub(super) fn parse_hermes_endpoint_entries(
    existing: &str,
) -> Result<(BTreeMap<String, ManagedHermesEndpoint>, Option<String>), String> {
    validate_hermes_managed_markers(existing)?;
    let Some((start, end, start_marker, end_marker)) = find_marked_block(existing) else {
        return Ok((BTreeMap::new(), None));
    };
    let block = existing[start..end + end_marker.len()]
        .trim_end()
        .to_string();
    let mut entries = BTreeMap::new();
    let mut current_name: Option<String> = None;
    let mut command: Option<String> = None;
    let mut args = Vec::new();
    let mut args_seen = false;
    let mut url: Option<String> = None;
    let flush = |entries: &mut BTreeMap<String, ManagedHermesEndpoint>,
                 current_name: &mut Option<String>,
                 command: &mut Option<String>,
                 args: &mut Vec<String>,
                 args_seen: &mut bool,
                 url: &mut Option<String>|
     -> Result<(), String> {
        if let Some(name) = current_name.take() {
            let endpoint = if let Some(url) = url.take() {
                ManagedHermesEndpoint::Http { url }
            } else {
                let command = command.take().ok_or_else(|| {
                    format!("existing Hermes MCP block is missing command or url for {name}")
                })?;
                if !*args_seen {
                    return Err(format!(
                        "existing Hermes MCP block is missing args for {name}"
                    ));
                }
                ManagedHermesEndpoint::Stdio(ManagedStdioEntry {
                    command,
                    args: std::mem::take(args),
                })
            };
            entries.insert(name, endpoint);
            *args_seen = false;
            command.take();
            args.clear();
        }
        Ok(())
    };
    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed == start_marker || trimmed == end_marker || trimmed == "mcp_servers:" {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("    ") {
            if let Some(name) = line
                .strip_prefix("  ")
                .and_then(|value| value.strip_suffix(':'))
            {
                flush(
                    &mut entries,
                    &mut current_name,
                    &mut command,
                    &mut args,
                    &mut args_seen,
                    &mut url,
                )?;
                current_name = Some(name.to_string());
                continue;
            }
        }
        if trimmed == "args:" {
            args_seen = true;
        } else if let Some(value) = trimmed.strip_prefix("command: ") {
            command = Some(
                serde_json::from_str(value)
                    .map_err(|_| "existing Hermes MCP command is not parseable".to_string())?,
            );
        } else if let Some(value) = trimmed.strip_prefix("url: ") {
            url = Some(
                serde_json::from_str(value)
                    .map_err(|_| "existing Hermes MCP url is not parseable".to_string())?,
            );
        } else if let Some(value) = trimmed.strip_prefix("- ") {
            args.push(
                serde_json::from_str(value)
                    .map_err(|_| "existing Hermes MCP arg is not parseable".to_string())?,
            );
        }
    }
    flush(
        &mut entries,
        &mut current_name,
        &mut command,
        &mut args,
        &mut args_seen,
        &mut url,
    )?;
    Ok((entries, Some(block)))
}

pub(in crate::api::lifecycle) fn parse_hermes_managed_entries(
    existing: &str,
) -> Result<(BTreeMap<String, ManagedStdioEntry>, Option<String>), String> {
    validate_hermes_managed_markers(existing)?;
    let Some((start, end, start_marker, end_marker)) = find_marked_block(existing) else {
        return Ok((BTreeMap::new(), None));
    };
    if end < start {
        return Err("existing Hermes MCP block markers are out of order".to_string());
    }
    let after_end = end + end_marker.len();
    let block = existing[start..after_end].trim_end().to_string();
    let mut entries = BTreeMap::new();
    let mut current_name: Option<String> = None;
    let mut current_command: Option<String> = None;
    let mut current_args: Vec<String> = Vec::new();
    let mut current_args_seen = false;
    let flush = |entries: &mut BTreeMap<String, ManagedStdioEntry>,
                 current_name: &mut Option<String>,
                 current_command: &mut Option<String>,
                 current_args: &mut Vec<String>,
                 current_args_seen: &mut bool|
     -> Result<(), String> {
        if let Some(name) = current_name.take() {
            let command = current_command.take().ok_or_else(|| {
                format!("existing Hermes MCP block is missing command for {name}")
            })?;
            if !*current_args_seen {
                return Err(format!(
                    "existing Hermes MCP block is missing args for {name}"
                ));
            }
            entries.insert(
                name,
                ManagedStdioEntry {
                    command,
                    args: std::mem::take(current_args),
                },
            );
            *current_args_seen = false;
        }
        Ok(())
    };
    for line in block.lines() {
        if line.trim() == "mcp_servers:" {
            continue;
        }
        if line.trim() == start_marker || line.trim() == end_marker {
            continue;
        }
        if line.trim() == "args:" {
            current_args_seen = true;
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("    ") {
            if let Some(name) = line
                .strip_prefix("  ")
                .and_then(|value| value.strip_suffix(':'))
            {
                flush(
                    &mut entries,
                    &mut current_name,
                    &mut current_command,
                    &mut current_args,
                    &mut current_args_seen,
                )?;
                current_name = Some(name.to_string());
                continue;
            }
        }
        if let Some(value) = line.trim().strip_prefix("command: ") {
            current_command = Some(
                serde_json::from_str::<String>(value)
                    .map_err(|_| "existing Hermes MCP command is not parseable".to_string())?,
            );
            continue;
        }
        if let Some(value) = line.trim().strip_prefix("- ") {
            current_args.push(
                serde_json::from_str::<String>(value)
                    .map_err(|_| "existing Hermes MCP arg is not parseable".to_string())?,
            );
        }
    }
    flush(
        &mut entries,
        &mut current_name,
        &mut current_command,
        &mut current_args,
        &mut current_args_seen,
    )?;
    Ok((entries, Some(block)))
}

mod markers;
use markers::*;
mod edit;
pub(super) use edit::*;

#[cfg(test)]
#[test]
fn reversed_markers_fail_validation() {
    assert!(markers::validate_hermes_managed_markers(
        "# codebaseGraph MCP servers end\n# codebaseGraph MCP servers start"
    )
    .is_err());
}
