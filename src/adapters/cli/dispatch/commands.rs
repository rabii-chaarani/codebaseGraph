use super::super::{
    agent_hooks::run_agent_hooks_command,
    materialization::{run_materialize, run_plan},
    mcp_command::run_mcp_command,
    reinstall::run_reinstall,
    setup::run_setup,
    uninstall::run_uninstall,
    watch::run_watch,
};
use std::io::Write;
pub(super) fn run<W: Write>(command: &str, args: &[String], stdout: &mut W) -> Result<(), String> {
    match command {
        "install" => run_setup(args, stdout),
        "reinstall" => run_reinstall(args, stdout),
        "uninstall" => run_uninstall(args, stdout),
        "build" => run_materialize(args, stdout),
        "plan" => run_plan(args, stdout),
        "watch" => run_watch(args, stdout),
        "mcp" => run_mcp_command(args, stdout),
        "agent-hooks" => run_agent_hooks_command(args, stdout),
        _ => super::graph_commands::run(command, args, stdout),
    }
}
