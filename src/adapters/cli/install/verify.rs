use super::McpInstallOptions;
use crate::api::CodebaseGraphApi;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    process::Command,
};

mod hooks;
mod report;
use hooks::verify_agent_hooks_for_install;
pub(in crate::adapters::cli) use report::verify_mcp_install;
mod commands;
mod process;
use commands::{descriptor_command, visibility_command};
mod checks;
mod configuration;
mod stdio;
mod visibility;
use checks::stdio_checks;
use configuration::configured;
use stdio::verify_stdio;
use visibility::verify_client_visibility;
pub(in crate::adapters::cli) fn attach_install_verification(
    mut payload: serde_json::Value,
    options: &McpInstallOptions,
) -> serde_json::Value {
    if !options.verify || options.dry_run {
        return payload;
    }
    if let Some(results) = payload
        .get_mut("results")
        .and_then(serde_json::Value::as_array_mut)
    {
        for result in results {
            attach_result_verification(result, options);
        }
    } else {
        attach_result_verification(&mut payload, options);
    }
    payload
}

fn attach_result_verification(result: &mut serde_json::Value, options: &McpInstallOptions) {
    if result["action"] == "skipped" || result.get("error").is_some() {
        return;
    }
    let client = result
        .get("client")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("generic")
        .to_string();
    let descriptor = result.get("descriptor").cloned().unwrap_or_default();
    let scope = result
        .get("scope")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("local");
    let config_path = result
        .get("path")
        .and_then(serde_json::Value::as_str)
        .map(Path::new)
        .or(options.client_config_path.as_deref());
    result["verification"] = verify_mcp_install(&descriptor, &client, scope, config_path);
    result["agent_hooks_verification"] =
        verify_agent_hooks_for_install(&descriptor, &client, options);
}

#[cfg(test)]
#[test]
fn failed_transport_cannot_be_hidden_by_client_visibility() {
    let result = report::combined("http", json!({"ok":false}), json!({"ok":true}));
    assert_eq!(result["ok"], false);
    assert_eq!(result["http"]["ok"], false);
}
#[cfg(test)]
#[test]
fn probe_requests_preserve_search_target_and_order() {
    let requests = stdio::parse_stdio_json_lines(stdio::payload("example").as_bytes());
    assert_eq!(requests.len(), 6);
    assert_eq!(requests[1]["method"], "notifications/initialized");
    assert_eq!(requests[4]["params"]["arguments"]["query"], "example");
    assert_eq!(requests[5]["id"], 5);
}

pub(in crate::adapters::cli) fn verify_migration(
    descriptor: &serde_json::Value,
) -> Result<(), String> {
    let mut command = descriptor_command(descriptor).ok_or("Invalid migration command")?;
    command.extend(["--refresh-policy".into(), "off".into()]);
    let probe = stdio::payload("")
        .lines()
        .take(3)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let output = process::run(&command, &probe).map_err(|e| e.to_string())?;
    let replies = stdio::parse_stdio_json_lines(&output.stdout);
    let checks = stdio_checks(&replies);
    if output.status.success() && checks["initialize"] && checks["tools_list"] {
        Ok(())
    } else {
        Err(format!(
            "Could not verify stdio tool catalog: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
