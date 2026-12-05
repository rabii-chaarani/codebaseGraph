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
        .map(|program| crate::client_process::ClientExecutable::discover(program))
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

fn file_adapter_result(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    dry_run: bool,
    existing_entry_policy: McpExistingEntryPolicy,
    legacy_server_names: &[String],
) -> Result<serde_json::Value, String> {
    let path = target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let existing = read_optional_text(&path)?;
    let adapter = adapter_id(&target.client, &target.scope);
    let rendered = render_client_config(
        adapter,
        existing.as_deref(),
        descriptor,
        existing_entry_policy,
        legacy_server_names,
    )?;
    let action = if dry_run {
        "dry_run".to_string()
    } else {
        rendered.action.clone()
    };
    if !dry_run && rendered.action != "unchanged" {
        write_text_atomic(&path, &rendered.text)?;
    }
    let payload = json!({
        "action": action,
        "client": target.client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "file_adapter",
        "path": path.to_string_lossy(),
        "command": serde_json::Value::Null,
        "descriptor": descriptor.as_json(),
        "entry": rendered.entry,
        "patch": rendered.patch,
        "payload": rendered.payload,
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": rendered.legacy_cleanup,
    });
    Ok(payload)
}

pub(in crate::api::lifecycle) fn native_client_command(
    client: &str,
    descriptor: &McpServerDescriptor,
    scope: &str,
) -> Option<Vec<String>> {
    match client {
        "codex" => Some(native_stdio_command(
            vec![
                "codex".to_string(),
                "mcp".to_string(),
                "add".to_string(),
                descriptor.name.clone(),
                "--".to_string(),
            ],
            descriptor,
        )),
        "claude" | "claude-project" => Some(native_stdio_command(
            vec![
                "claude".to_string(),
                "mcp".to_string(),
                "add".to_string(),
                "--transport".to_string(),
                "stdio".to_string(),
                "--scope".to_string(),
                install_scope(client, scope),
                descriptor.name.clone(),
                "--".to_string(),
            ],
            descriptor,
        )),
        "openclaw" => Some(vec![
            "openclaw".to_string(),
            "mcp".to_string(),
            "set".to_string(),
            descriptor.name.clone(),
            serde_json::to_string(&descriptor.stdio_entry(true, false)).ok()?,
        ]),
        _ => None,
    }
}

fn native_stdio_command(mut command: Vec<String>, descriptor: &McpServerDescriptor) -> Vec<String> {
    command.push(descriptor.command.clone());
    command.extend(descriptor.args.iter().cloned());
    command
}

fn subprocess_error(completed: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&completed.stdout)
        .trim()
        .to_string();
    let stderr = String::from_utf8_lossy(&completed.stderr)
        .trim()
        .to_string();
    let output = [stdout, stderr]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let code = completed.status.code().unwrap_or(1);
    if output.is_empty() {
        format!("exit {code}")
    } else {
        format!("exit {code}: {output}")
    }
}
