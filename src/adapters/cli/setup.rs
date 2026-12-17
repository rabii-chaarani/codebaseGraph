use super::{format::setup_help, watch::SetupOptions};
use crate::api::{
    CodebaseGraphApi, OperationRequest, OutputFormat, RepoSelector, RepositoryLifecycleRequest,
};
use std::io::Write;

pub(super) fn run_setup<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = SetupOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", setup_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let request = options.lifecycle_request("setup");
    let output = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Setup(request))
        .map_err(|error| error.message)?
        .payload;
    writeln!(
        stdout,
        "{}",
        serde_json::to_string_pretty(&output).map_err(|error| error.to_string())?
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}
impl SetupOptions {
    pub(super) fn lifecycle_request(&self, action: &str) -> RepositoryLifecycleRequest {
        RepositoryLifecycleRequest {
            repo: RepoSelector {
                repo_root: self.repo_root.clone(),
                config_path: None,
                db_path: None,
                manifest_path: None,
            },
            action: action.to_string(),
            output_format: OutputFormat::Typed,
            dry_run: self.dry_run,
            mcp_client: Some(self.mcp_client.clone()),
            agent_hooks: self.agent_hooks.clone(),
            mcp_config_path: self.mcp_config_path.clone(),
            instructions_target: Some(self.instructions_target.clone()),
            skip_mcp_config: self.skip_mcp_config,
            mcp_transport: self.mcp_transport,
            mcp_daemon_port: self.mcp_daemon_port,
            mode: self.mode.clone(),
            include_fts: self.include_fts,
        }
    }
}
#[cfg(test)]
#[test]
fn reinstall_maps_dry_run_without_changing_action() {
    let options = SetupOptions::parse(&["--dry-run".into()]).unwrap();
    let request = options.lifecycle_request("reinstall");
    assert!(request.dry_run);
    assert_eq!(request.action, "reinstall");
}
