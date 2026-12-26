use super::*;
pub(super) fn run(action: &str, args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    let options = AgentHooksOptions::parse(&args[1..], action)?;
    if options.help {
        writeln!(stdout, "{}", agent_hooks_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    if action == "run" {
        return execute::run(&options, stdout);
    }
    let payload = manage::apply(action, &options)?;
    writeln!(
        stdout,
        "{}",
        serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?
    )
    .map_err(|error| error.to_string())
}
