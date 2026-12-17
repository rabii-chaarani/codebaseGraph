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

mod endpoint;
mod policy;
mod prepare;
impl InstallPlan {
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

mod restore;
mod rollback;

#[cfg(test)]
#[test]
fn rollback_keeps_primary_first() {
    assert_eq!(
        rollback::describe("one".into(), vec!["two".into(), "three".into()], false),
        "one; two; three"
    );
}

#[cfg(test)]
#[test]
fn hooks_require_daemon_even_for_stdio() {
    assert!(policy::local(McpTransport::Stdio, "codex", true));
    assert!(!policy::local(McpTransport::Stdio, "codex", false));
}
