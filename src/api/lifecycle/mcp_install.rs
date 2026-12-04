use super::daemon::{
    attach_daemon_payload, ensure_http_config, ensure_managed_daemon, stop_managed_daemon,
};
use super::files::{restore_file, snapshot_file, FileSnapshots};
use super::hooks::{
    reconcile_agent_hooks_for_mcp_install, snapshot_agent_hook_files_for_selection,
};
use super::mcp::descriptor::build_mcp_descriptor;
use super::mcp::install::install_mcp_endpoint;
use super::mcp::metadata::manual_metadata_client;
use super::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor,
};
use super::repository_mcp::snapshot_mcp_registration_files_for_request;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, McpInstallRequest, McpTransport};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn install_mcp_client(
    request: &McpInstallRequest,
    runtime: &RepoRuntime,
) -> Result<Value, ApiError> {
    InstallPlan::prepare(request, runtime)
        .and_then(|plan| plan.run(request, runtime))
        .map_err(|error| ApiError::new("mcp_install_failed", error))
}

struct InstallPlan {
    transport: McpTransport,
    descriptor: McpServerDescriptor,
    endpoint: McpEndpointDescriptor,
    options: McpClientInstallOptions,
    preflight: Value,
    needs_local_daemon: bool,
}

impl InstallPlan {
    fn prepare(request: &McpInstallRequest, runtime: &RepoRuntime) -> Result<Self, String> {
        let transport = request.transport.resolved();
        let http = if transport == McpTransport::HttpDaemon {
            let path = runtime.config_path.as_deref().ok_or_else(|| {
                "http-daemon transport requires an installed repository setup config".to_string()
            })?;
            Some(ensure_http_config(
                path,
                &runtime.repo_root,
                request.daemon_port,
                true,
            )?)
        } else {
            None
        };
        let descriptor = descriptor_for(request, runtime)?;
        let endpoint = match http {
            Some(http) => McpEndpointDescriptor::StreamableHttp {
                url: http.url,
                headers: BTreeMap::new(),
            },
            None => descriptor.endpoint(transport)?,
        };
        let options = McpClientInstallOptions {
            client: request.client.clone(),
            scope: request.scope.clone(),
            client_config_path: request.client_config_path.clone(),
            dry_run: request.dry_run,
            install_method: McpInstallMode::Auto,
            existing_entry_policy: McpExistingEntryPolicy::Replace,
            legacy_server_names: Vec::new(),
        };
        let mut preflight_options = options.clone();
        preflight_options.dry_run = true;
        let preflight = install_mcp_endpoint(&descriptor, &endpoint, &preflight_options)?;
        let hooks_require_daemon =
            !crate::agent_hooks::resolve_agent_hook_clients(&request.agent_hooks, &request.client)?
                .is_empty();
        let needs_local_daemon = hooks_require_daemon
            || (transport == McpTransport::HttpDaemon
                && (request.client == "all" || !manual_metadata_client(&request.client)));
        Ok(Self {
            transport,
            descriptor,
            endpoint,
            options,
            preflight,
            needs_local_daemon,
        })
    }

    fn run(mut self, request: &McpInstallRequest, runtime: &RepoRuntime) -> Result<Value, String> {
        if request.dry_run {
            let daemon = self.start_daemon(request.daemon_port, true)?;
            let hooks = self.reconcile_hooks(request, runtime, true)?;
            return Ok(install_payload(self.preflight, daemon, hooks));
        }

        let config = runtime
            .config_path
            .as_deref()
            .map(|path| snapshot_file(path).map(|previous| (path, previous)))
            .transpose()?;
        let hooks = snapshot_agent_hook_files_for_selection(
            &request.agent_hooks,
            &request.client,
            &runtime.repo_root,
        )?;
        self.write_http_config(request, runtime)?;
        let registrations = snapshot_mcp_registration_files_for_request(request, &self.descriptor)?;
        let rollback = InstallRollback {
            config,
            hooks,
            registrations,
            native_registration: request.client_config_path.is_none(),
        };
        let daemon = match self.start_daemon(request.daemon_port, false) {
            Ok(daemon) => daemon,
            Err(error) => {
                let _ = rollback.restore_config();
                return Err(error);
            }
        };
        let result = install_mcp_endpoint(&self.descriptor, &self.endpoint, &self.options)
            .and_then(|payload| {
                self.reconcile_hooks(request, runtime, false)
                    .map(|hooks| (payload, hooks))
            });
        match result {
            Ok((payload, hooks)) => Ok(install_payload(payload, daemon, hooks)),
            Err(error) => Err(rollback.finish(
                error,
                daemon.as_ref(),
                self.descriptor.setup_config_path.as_deref(),
            )),
        }
    }

    fn write_http_config(
        &mut self,
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<(), String> {
        if self.transport == McpTransport::HttpDaemon {
            let path = runtime
                .config_path
                .as_deref()
                .expect("HTTP config path was validated");
            ensure_http_config(path, &runtime.repo_root, request.daemon_port, false)?;
            self.descriptor = descriptor_for(request, runtime)?;
        }
        Ok(())
    }

    fn start_daemon(&self, port: Option<u16>, dry_run: bool) -> Result<Option<Value>, String> {
        if !self.needs_local_daemon {
            return Ok(None);
        }
        let path = self
            .descriptor
            .setup_config_path
            .as_deref()
            .ok_or_else(|| "managed MCP daemon requires a setup config path".to_string())?;
        ensure_managed_daemon(path, port, dry_run).map(Some)
    }

    fn reconcile_hooks(
        &self,
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
        dry_run: bool,
    ) -> Result<Value, String> {
        reconcile_agent_hooks_for_mcp_install(
            &request.agent_hooks,
            &request.client,
            &runtime.repo_root,
            runtime.config_path.as_deref(),
            dry_run,
            true,
            Some(&self.descriptor.command),
        )
    }
}

fn descriptor_for(
    request: &McpInstallRequest,
    runtime: &RepoRuntime,
) -> Result<McpServerDescriptor, String> {
    build_mcp_descriptor(
        request.name.clone(),
        runtime.config_path.clone(),
        Some(runtime.repo_root.clone()),
    )
}

fn install_payload(registration: Value, daemon: Option<Value>, hooks: Value) -> Value {
    let mut payload = attach_daemon_payload(registration, daemon);
    payload["agent_hooks"] = hooks;
    payload
}

struct InstallRollback<'a> {
    config: Option<(&'a Path, Option<Vec<u8>>)>,
    hooks: FileSnapshots,
    registrations: FileSnapshots,
    native_registration: bool,
}

impl InstallRollback<'_> {
    fn restore_config(&self) -> Result<(), String> {
        match &self.config {
            Some((path, previous)) => restore_file(path, previous.as_deref()),
            None => Ok(()),
        }
    }

    fn finish(self, error: String, daemon: Option<&Value>, setup_path: Option<&Path>) -> String {
        let mut errors = Vec::new();
        if let Some(path) =
            setup_path.filter(|_| daemon.is_some_and(|payload| payload["action"] == "started"))
        {
            if let Err(cleanup) = stop_managed_daemon(path, true, false) {
                errors.push(format!("daemon rollback failed: {cleanup}"));
            }
        }
        if let Err(cleanup) = self.restore_config() {
            errors.push(format!("config rollback failed: {cleanup}"));
        }
        restore_files(&self.hooks, "hook", &mut errors);
        restore_files(&self.registrations, "MCP registration", &mut errors);
        if self.native_registration {
            errors.push(
                "native client registration rollback is best effort; inspect the host config if native installation ran"
                    .to_string(),
            );
        }
        if errors.is_empty() {
            error
        } else {
            format!("{error}; {}", errors.join("; "))
        }
    }
}

fn restore_files(snapshots: &FileSnapshots, label: &str, errors: &mut Vec<String>) {
    for (path, previous) in snapshots {
        if let Err(cleanup) = restore_file(path, previous.as_deref()) {
            errors.push(format!("{label} rollback failed: {cleanup}"));
        }
    }
}
