use crate::support::run_command as run;
use std::path::Path;
use std::process::Command;

mod audit;
mod load_commands;
mod package;
mod signing;
#[cfg(test)]
use load_commands::{parse_macos_minimum, parse_rpaths};
pub use package::{sign_package, validate_package};

fn verify_signature(path: &Path) -> Result<(), String> {
    let mut command = Command::new("codesign");
    command.args(["--verify", "--strict"]).arg(path);
    run(
        &mut command,
        &format!("strict code-signature verification for {}", path.display()),
    )
}

fn output(command: &mut Command, description: &str) -> Result<String, String> {
    let result = command
        .output()
        .map_err(|error| format!("failed to run {description}: {error}"))?;
    if !result.status.success() {
        return Err(format!(
            "{description} failed with status {}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    String::from_utf8(result.stdout)
        .map_err(|error| format!("{description} returned non-UTF-8 output: {error}"))
}

#[cfg(test)]
mod tests;
