use crate::api::lifecycle::files::{read_optional_text, write_text_atomic};
use crate::api::lifecycle::mcp::formats::render_client_config;
use crate::api::lifecycle::mcp::http_install::install_mcp_http_endpoint;
use crate::api::lifecycle::mcp::metadata::{
    copilot_studio_metadata, manual_legacy_cleanup_payload,
};
use crate::api::lifecycle::mcp::target::{
    adapter_id, install_scope, resolve_mcp_target, supported_mcp_clients,
};
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor, McpTargetLocality, ResolvedMcpTarget,
};
use serde_json::json;

pub fn install_mcp_server(
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let client = options.client.trim().to_ascii_lowercase();
    let scope = options.scope.trim().to_ascii_lowercase();
    if client != "all" && !supported_mcp_clients().contains(&client.as_str()) {
        return Err(format!("unsupported MCP client: {client}"));
    }
    if !matches!(scope.as_str(), "local" | "user" | "project") {
        return Err("MCP install scope must be local, user, or project".to_string());
    }
    if client == "all" {
        let results = supported_mcp_clients()
            .iter()
            .copied()
            .map(|client| {
                install_mcp_client_configuration(client, &scope, descriptor, options)
                    .unwrap_or_else(|error| {
                        json!({
                            "action": "failed",
                            "client": client,
                            "scope": install_scope(client, &scope),
                            "server_name": &descriptor.name,
                            "method": serde_json::Value::Null,
                            "path": serde_json::Value::Null,
                            "command": serde_json::Value::Null,
                            "descriptor": descriptor.as_json(),
                            "entry": {},
                            "target_locality": serde_json::Value::Null,
                            "legacy_cleanup": {"action": "not_run"},
                            "error": error,
                        })
                    })
            })
            .collect::<Vec<_>>();
        return Ok(json!({ "results": results }));
    }
    install_mcp_client_configuration(&client, &scope, descriptor, options)
}

pub fn install_mcp_endpoint(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    match endpoint {
        McpEndpointDescriptor::Stdio { .. } => install_mcp_server(descriptor, options),
        McpEndpointDescriptor::StreamableHttp { .. } => {
            install_mcp_http_endpoint(descriptor, endpoint, options)
        }
    }
}

fn install_mcp_client_configuration(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let target = resolve_mcp_target(
        client,
        scope,
        descriptor,
        options.client_config_path.clone(),
    )?;
    let native_command = native_client_command(client, descriptor, &target.scope);
    let can_use_native = matches!(options.install_method, McpInstallMode::Auto)
        && options.client_config_path.is_none()
        && options.legacy_server_names.is_empty()
        && target.locality == McpTargetLocality::Shared;

    let native_executable = native_command
        .as_ref()
        .filter(|_| can_use_native)
        .and_then(|command| command.first())
        .map(|program| crate::client_process::discover(program))
        .transpose()?
        .flatten();
    // Construct and validate the invocation before reporting a dry run or
    // falling back to a file write. Encoding failures must not select a
    // different installation path.
    let mut native_process = match (&native_executable, &native_command, &target.path) {
        (Some(executable), Some(command), Some(path)) => {
            let mut process = executable.command(&command[1..])?;
            if crate::client_config::configure_command(&mut process, client, path)? {
                #[cfg(windows)]
                if process.get_current_dir().is_none() {
                    process.current_dir(&descriptor.repo_root);
                }
                Some(process)
            } else {
                None
            }
        }
        _ => None,
    };
    let native_available = native_process.is_some();
    if target.locality == McpTargetLocality::Manual {
        let metadata = copilot_studio_metadata(descriptor);
        return Ok(json!({
            "action": if options.dry_run { "dry_run" } else { "reported" },
            "client": client,
            "scope": target.scope,
            "server_name": descriptor.name,
            "method": "manual_metadata",
            "path": serde_json::Value::Null,
            "command": serde_json::Value::Null,
            "descriptor": descriptor.as_json(),
            "entry": metadata["stdio"].clone(),
            "payload": metadata,
            "target_locality": target.locality.as_str(),
            "legacy_cleanup": manual_legacy_cleanup_payload(client, &options.legacy_server_names),
        }));
    }

    if can_use_native && options.dry_run && native_available {
        return Ok(json!({
            "action": "dry_run",
            "client": client,
            "scope": target.scope,
            "server_name": descriptor.name,
            "method": "native_cli",
            "path": serde_json::Value::Null,
            "command": native_command,
            "descriptor": descriptor.as_json(),
            "entry": descriptor.stdio_entry(false, false),
            "target_locality": target.locality.as_str(),
            "legacy_cleanup": {"action": "unchanged", "requested": &options.legacy_server_names},
        }));
    }
    if can_use_native && !options.dry_run && native_available {
        let Some(command) = native_command.clone() else {
            return file_adapter_result(
                &target,
                descriptor,
                options.dry_run,
                options.existing_entry_policy,
                &options.legacy_server_names,
            );
        };
        let completed = native_process
            .as_mut()
            .ok_or_else(|| "native client invocation is unavailable".to_string())?
            .output()
            .map_err(|error| format!("failed to run native client installer: {error}"))?;
        if completed.status.success() {
            return Ok(json!({
                "action": "updated",
                "client": client,
                "scope": target.scope,
                "server_name": descriptor.name,
                "method": "native_cli",
                "path": serde_json::Value::Null,
                "command": command,
                "descriptor": descriptor.as_json(),
                "entry": descriptor.stdio_entry(false, false),
                "target_locality": target.locality.as_str(),
                "legacy_cleanup": {"action": "unchanged", "requested": &options.legacy_server_names},
            }));
        }
        let error = subprocess_error(&completed);
        let mut payload = file_adapter_result(
            &target,
            descriptor,
            options.dry_run,
            options.existing_entry_policy,
            &options.legacy_server_names,
        )?;
        payload["native_command"] = json!(command);
        payload["native_error"] = json!(error);
        return Ok(payload);
    }

    let native_error = native_command
        .as_ref()
        .filter(|_| can_use_native)
        .and_then(|command| {
            command.first().and_then(|executable| {
                if native_executable.is_some() {
                    None
                } else {
                    Some(format!("{executable} executable not found"))
                }
            })
        });
    let mut payload = file_adapter_result(
        &target,
        descriptor,
        options.dry_run,
        options.existing_entry_policy,
        &options.legacy_server_names,
    )?;
    if let Some(command) = native_command {
        payload["native_command"] = json!(command);
    }
    if let Some(error) = native_error {
        payload["native_error"] = json!(error);
    }
    Ok(payload)
}

mod file;
use file::file_adapter_result;
mod command;
pub(in crate::api::lifecycle) use command::native_client_command;
mod diagnostics;
use diagnostics::subprocess_error;

#[cfg(test)]
#[test]
fn claude_command_sets_project_scope() {
    let descriptor = McpServerDescriptor {
        name: "example".into(),
        command: "tool".into(),
        args: vec![],
        repo_root: "repo".into(),
        timeout: 10,
        setup_config_path: None,
        tool_policy: None,
        manual_http_metadata: None,
    };
    let cmd = command::claude("claude-project", "user", &descriptor);
    assert_eq!(cmd[6], "project");
    assert_eq!(cmd.last().unwrap(), "tool");
}
