use crate::agent_hooks::{
    reconcile_agent_hooks, remove_agent_hooks, resolve_agent_hook_clients, run_agent_hook_stdin,
    verify_agent_hooks, AgentHookClient, MANAGED_ID,
};
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Clone)]
struct AgentHooksOptions {
    client: String,
    repo_root: Option<PathBuf>,
    config: Option<PathBuf>,
    dry_run: bool,
    verify: bool,
    managed_id: String,
    help: bool,
}
mod execute;
mod manage;
mod options;
mod paths;
mod values;
pub(in crate::adapters::cli) fn run_agent_hooks_command<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let action = args.first().map(String::as_str).unwrap_or("help");
    if matches!(action, "-h" | "--help" | "help") {
        writeln!(stdout, "{}", agent_hooks_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    match action {
        "run" | "install" | "remove" | "verify" => action::run(action, args, stdout),
        other => Err(format!(
            "unknown agent-hooks command: {other}\n\n{}",
            agent_hooks_help()
        )),
    }
}

pub(in crate::adapters::cli) fn agent_hooks_help() -> &'static str {
    "codebase-graph agent-hooks\n\nUSAGE:\n  codebase-graph agent-hooks install --client <codex|claude|github-copilot|all> [--repo-root <path>] [--config <path>] [--dry-run]\n  codebase-graph agent-hooks remove --client <codex|claude|github-copilot|all> [--repo-root <path>] [--config <path>] [--dry-run]\n  codebase-graph agent-hooks verify --client <codex|claude|github-copilot|all> [--repo-root <path>] [--config <path>]\n  codebase-graph agent-hooks run --client <codex|claude|github-copilot> --config <path> --managed-id codebase-graph-v1\n\nHooks are advisory, fail open within a bounded deadline, and use the existing managed loopback MCP daemon."
}

mod action;
mod install;
#[cfg(test)]
mod tests;
