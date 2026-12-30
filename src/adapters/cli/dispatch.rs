mod commands;
mod exit;
mod response;
mod syntax;
use super::format::top_level_help;
pub use exit::error_exit_code;
use std::io::Write;
pub fn run<I, S, W>(args: I, stdout: &mut W) -> Result<(), String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
    W: Write,
{
    let args: Vec<String> = args.into_iter().map(Into::into).collect();
    match args.split_first() {
        Some((command, rest)) if !matches!(command.as_str(), "-h" | "--help") => {
            commands::run(command, rest, stdout)
        }
        _ => writeln!(stdout, "{}", top_level_help()).map_err(|error| error.to_string()),
    }
}

fn unknown_command(command: &str) -> String {
    format!("unknown command: {command}\n\n{}", top_level_help())
}
